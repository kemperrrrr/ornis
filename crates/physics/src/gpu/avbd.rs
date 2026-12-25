//! GPU AVBD solver: rung-1 inertial diagonal kernel, rung-2 contact-row
//! kernel, and rung-3 multi-row + scalar-dual kernels with device execution.
//!
//! All device entries are translated from Rust through LLVM IR
//! (`crates/gpu-avbd`): `cs_main` is the rung-1 inertial Hessian diagonal plus
//! its diagonal LDL; `cs_main_row` is the rung-2 one contact row stamped per
//! body plus the dense 6x6 LDL with a breakdown flag; `cs_main_multi`
//! (`crate::gpu::avbd_multi_wgsl`, artifact `avbd_multi_generated.wgsl`) is
//! the rung-3 per-body solve over **any number** of stamped scalar rows
//! ([`GpuAvbdMultiSystem`] + flattened [`GpuAvbdRow`], pure-angular rows
//! included) with dense 6x6 LDL; `cs_main_dual`
//! (`crate::gpu::avbd_dual_wgsl`, `avbd_dual_generated.wgsl`) is the scalar
//! dual update (`crate::gpu::WgpuAvbdDualSolver`), while `cs_main_scene_dual`
//! applies the full contact gates (elliptical Coulomb cone on the packed
//! friction frame, rolling/torsion couples) and every supported joint gate in
//! one dispatch over a packed scene, sharing the unified colour-loop
//! submission with the primal work. This module owns what the
//! kernels read and what the host stages: [`GpuAvbdMass`] and the CPU
//! references ([`avbd_inertial_hessian_diag`], [`avbd_diag_solve_cpu`],
//! [`avbd_stamp_row_cpu`], [`avbd_stamp_angular_row_cpu`],
//! [`avbd_ldl_6x6_cpu`], [`avbd_stage_multi_solve`]), the
//! [`GpuAvbdStub`]/[`GpuAvbdDispatch`] seam, the rung-2 [`WgpuAvbdSolver`],
//! and the rung-3 [`WgpuAvbdMultiSolver`]. Host-side rung-3 staging lives on
//! `AvbdEngine` (`gpu_avbd_multi_systems`, `gpu_avbd_coloring`, …). Rung 3 is
//! the full opt-in GPU `AvbdEngine::step`: the device-resident iteration loop
//! runs every `ITERS` iteration of all colours plus both dual domains in one
//! submission, keeping poses and dual state in device buffers, and reads poses
//! back once per step. The contact dual covers anisotropic friction and
//! rolling/torsion couples. The authoritative fallback stays on CPU. Moved
//! verbatim from `gpu.rs` (phase 3); rung 2 added in place; rung-3
//! infrastructure added.

use ornis_macros::WgslStruct;

mod multi_colors;
mod multi_dual;

pub use multi_dual::{AVBD_SCENE_DUAL_ENTRY, avbd_scene_dual_wgsl};

use super::{GpuBodyState, GpuDispatchError};
use crate::avbd::{ANGULAR_OFFSET, AvbdEngine, SPATIAL_DOF, solve_6x6, world_inertia};
use crate::body::{BodyType, RigidBody};
// `AvbdEngine::step_cpu` is inherent; no `PhysicsEngine` trait import needed.
use bytemuck::Zeroable as _;

/// Numerical zero for host-side guards: time steps, diagonal entries and
/// Hessian components at or below this magnitude are treated as exactly
/// zero (degenerate axis, unsteppable dt).
///
/// The kernels carry the same threshold as their own literal: `crates/gpu-avbd`
/// spells it in Rust, and the translator emits the constant where it is used.
const DEGENERATE_EPS: f32 = ornis_gpu_abi::thresholds::DEGENERATE;
/// Minimum power-of-two body capacity for AVBD GPU buffers.
const MIN_BUFFER_CAP: usize = 64;
/// Bytes per `f32` / WGSL `f32` storage element.
const F32_BYTES: u64 = 4;
/// Threshold shared by `f32`-encoded shader booleans on the host.
pub(crate) const GPU_BOOL_THRESHOLD: f32 = 0.5;
/// Bytes reserved for a single uniform block.
///
/// The count block is 8 `u32` words (#350: body count, joints, point/joint/
/// element offsets, element count and two pads); the dt block keeps the
/// `vec4`-sized params shape.
const UNIFORM_BLOCK_BYTES: u64 = 32;
/// Bind-group slot for the body-count uniform.
const BINDING_COUNT: u32 = 3;
/// Bind-group slot for the dt uniform.
const BINDING_DT: u32 = 4;

// ---------------------------------------------------------------------------
// AVBD inertial mass roster (rung 1 device input)
// ---------------------------------------------------------------------------

/// Per-body mass roster for the AVBD device rung: body-frame inertia
/// diagonal + inverse mass. Field order is layout-driven: `inertia`
/// (`vec3<f32>`, 16-aligned) first so no padding is needed — the struct is
/// exactly 16 bytes (see the layout test below). `align(16)`: the roster
/// also nests by value inside [`GpuAvbdSystem`], and nested structs must be
/// 16-byte aligned for the WGSL layout walk.
#[repr(C, align(16))]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
pub struct GpuAvbdMass {
    /// Body-frame inertia diagonal.
    pub inertia: [f32; 3],
    /// Inverse mass (0 for non-dynamics).
    pub inv_mass: f32,
}

impl GpuAvbdMass {
    /// Build a mass roster entry from a rigid body. Statics and kinematics
    /// zero out. Pure (no device).
    pub fn from_body(b: &RigidBody) -> Self {
        if b.body_type == BodyType::Dynamic {
            Self {
                inertia: b.inertia.to_array(),
                inv_mass: b.inv_mass,
            }
        } else {
            Self {
                inertia: [0.0; ANGULAR_OFFSET],
                inv_mass: 0.0,
            }
        }
    }
}

/// Inertial Hessian diagonal for one AVBD body (rung-1 lumped/Kurtz-style
/// approximation): `[m/dt² × 3, I/dt² × 3]`.
///
/// This is the exact diagonal of the inertial block [`crate::avbd`]'s
/// `solve_body` assembles before contact rows for the linear part
/// (`m/dt²` with `m = 1/inv_mass`); the angular part keeps the body-frame
/// diagonal and drops the world off-diagonal coupling, so it is exact for
/// isotropic bodies (spheres/cubes) and a documented approximation
/// otherwise. Rung 3 ([`avbd_stage_multi_solve`]) assembles the full world
/// block instead; this diagonal remains the rung-1/rung-2 contract.
/// Statics (`inv_mass <= 0`) and non-positive `dt` yield zeros.
/// Pure (no device) so unit tests pin it without an adapter.
pub fn avbd_inertial_hessian_diag(inv_mass: f32, inertia: [f32; 3], dt: f32) -> [f32; SPATIAL_DOF] {
    // Non-positive or non-finite inputs assemble nothing (matches the
    // shader guards, which test the positive form and zero otherwise —
    // NaN fails both spellings and lands on zeros either way).
    if !inv_mass.is_finite() || inv_mass <= 0.0 || !dt.is_finite() || dt <= 0.0 {
        return [0.0; SPATIAL_DOF];
    }
    let dt2 = dt * dt;
    if !dt2.is_finite() || dt2 <= DEGENERATE_EPS {
        return [0.0; SPATIAL_DOF];
    }
    let lin = 1.0 / (inv_mass * dt2);
    [
        lin,
        lin,
        lin,
        inertia[0] / dt2,
        inertia[1] / dt2,
        inertia[2] / dt2,
    ]
}

/// Diagonal LDL solve (L = I, D = diag): `x[i] = rhs[i] / diag[i]`,
/// degenerate axes (`<= DEGENERATE_EPS`) solve to `0.0` — statics and sleepers
/// (zeroed mass model) carry no correction.
///
/// This mirrors the `avbd_diag_solve` shader helper exactly (WGSL has no
/// `Option`); on strictly positive systems it agrees with the dense AVBD
/// LDL within float tolerance (pinned by test, never bit-identical by
/// promise). Full 6x6 device LDL with breakdown signaling is a later rung.
pub fn avbd_diag_solve_cpu(
    diag: [f32; SPATIAL_DOF],
    rhs: [f32; SPATIAL_DOF],
) -> [f32; SPATIAL_DOF] {
    let mut out = [0.0f32; SPATIAL_DOF];
    for i in 0..SPATIAL_DOF {
        if diag[i] > DEGENERATE_EPS {
            out[i] = rhs[i] / diag[i];
        }
    }
    out
}
// ---------------------------------------------------------------------------
// STUB spike-interface: rung-1 GPU AVBD kernel
// ---------------------------------------------------------------------------

/// STUB dispatch seam for the rung-1 GPU AVBD kernel.
///
/// Rung 1 pins the per-body inertial contract in the shader: the kernel
/// below assembles the lumped Hessian diagonal from the mass roster and
/// solves the diagonal LDL system (helpers stitched via `helpers(...)`).
/// Contact rows, the dense 6x6 LDL and device execution are not part of
/// this seam: they live in the rung-2 [`WgpuAvbdSolver`] and rung-3
/// [`WgpuAvbdMultiSolver`] below. Stepping through the stub always falls
/// back to the CPU [`AvbdEngine`]; the kernel moves no engine state yet.
/// Honest by construction: `runs_on_device` returns `false` until a real
/// dispatch lands here.
///
/// Unwired spike surface (no engine holds one yet), hence `allow(dead_code)`.
#[allow(dead_code)]
pub trait GpuAvbdDispatch {
    /// Advance `engine` by `dt`. CPU fallback until the device path lands.
    fn step_avbd(&self, engine: &mut AvbdEngine, dt: f32);
    /// Whether stepping touches the device. `false` while the stub falls back.
    fn runs_on_device(&self) -> bool;
}

/// STUB GPU AVBD solver: config + CPU reference, no device path.
///
/// Holds only the buffer-size bound a future dispatch will need. Pair with
/// [`avbd_stub_wgsl`] for the rung-1 kernel source (inertial Hessian
/// diagonal + diagonal LDL, no contacts yet).
///
/// [`AvbdEngine::set_gpu_avbd`] can attach one, but it never dispatches:
/// `runs_on_device` is always `false`, so attaching is inert and does not
/// count a GPU fallback. Kept for the dispatch-seam tests; rung-3 device
/// work uses [`WgpuAvbdMultiSolver`].
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct GpuAvbdStub {
    /// Maximum bodies one future dispatch covers (buffer-size bound only,
    /// not a physics bound — mirrors the `GpuSequentialImpulse` caps).
    pub max_bodies: usize,
}

impl GpuAvbdStub {
    /// Describe a stub dispatch for up to `max_bodies` bodies.
    #[allow(dead_code)]
    pub fn new(max_bodies: usize) -> Self {
        Self { max_bodies }
    }

    /// Whether stepping touches the device. Always `false` on the stub.
    pub fn runs_on_device(&self) -> bool {
        false
    }

    /// Honest CPU reference: steps the CPU AVBD engine in place
    /// (non-recursive; does not consult any attached GPU dispatch).
    pub fn step_cpu(&self, engine: &mut AvbdEngine, dt: f32) {
        engine.step_cpu(dt);
    }

    /// Build the device mass roster for `bodies`: one [`GpuAvbdMass`] per
    /// body (dynamics carry their mass model, everything else zeroes).
    /// Pure (no device); the future dispatch will upload this verbatim.
    /// Entries mirror [`avbd_inertial_hessian_diag`]'s inputs exactly.
    #[allow(dead_code)]
    pub fn mass_roster(&self, bodies: &[RigidBody]) -> Vec<GpuAvbdMass> {
        bodies.iter().map(GpuAvbdMass::from_body).collect()
    }

    /// CPU reference for the rung-1 device dispatch: assemble the inertial
    /// Hessian diagonal per body and solve the diagonal LDL system —
    /// exactly what `cs_main` computes per invocation. The future
    /// device path validates against this (tolerance, never bit-identical).
    /// Returns `None` only on a body/rhs length mismatch.
    #[allow(dead_code)]
    pub fn stage_diag_solve(
        &self,
        bodies: &[RigidBody],
        rhs: &[[f32; SPATIAL_DOF]],
        dt: f32,
    ) -> Option<Vec<[f32; SPATIAL_DOF]>> {
        if bodies.len() != rhs.len() {
            return None;
        }
        bodies
            .iter()
            .zip(rhs.iter())
            .map(|(b, r)| {
                let m = GpuAvbdMass::from_body(b);
                let h = avbd_inertial_hessian_diag(m.inv_mass, m.inertia, dt);
                Some(avbd_diag_solve_cpu(h, *r))
            })
            .collect()
    }
}

impl GpuAvbdDispatch for GpuAvbdStub {
    fn step_avbd(&self, engine: &mut AvbdEngine, dt: f32) {
        self.step_cpu(engine, dt);
    }

    fn runs_on_device(&self) -> bool {
        self.runs_on_device()
    }
}

/// Rung-1 entry point of the translated module.
///
/// The stub has no pipeline yet (spike surface, like [`avbd_stub_wgsl`]), so the
/// name is dead until one exists — the artifact is what pins it.
#[allow(dead_code)]
pub const AVBD_STUB_ENTRY: &str = "cs_main";

/// Rung-1 kernel WGSL: the inertial Hessian diagonal and its diagonal LDL,
/// translated from Rust through LLVM IR (`crates/gpu-avbd`, artifact
/// `avbd_stub_generated.wgsl`). Pure (no device) so tests pin it without an
/// adapter.
///
/// Unwired spike surface (no engine holds one yet), hence `allow(dead_code)`.
#[allow(dead_code)]
pub fn avbd_stub_wgsl() -> String {
    include_str!("avbd_stub_generated.wgsl").to_owned()
}

// ---------------------------------------------------------------------------
// Rung 2: one contact row + dense 6x6 LDL on the device
// ---------------------------------------------------------------------------

/// One contact-row input for the rung-2 device kernel: the exact arguments
/// `AvbdEngine::solve_body` stamps per body side (constraint direction,
/// world lever arm, penalty, row force, side sign).
///
/// Layout-driven: `axis` (`vec3<f32>`, 16-aligned) + `pen` fill 16 bytes,
/// `lever` + `force` fill 16 bytes, `sign` + explicit padding fill 16 bytes —
/// 48 bytes total (see the layout test). `align(16)`: rows nest by value
/// inside [`GpuAvbdSystem`], and nested structs must be 16-byte aligned
/// for the WGSL layout walk.
#[repr(C, align(16))]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
pub struct GpuAvbdRow {
    /// Constraint direction, A-side (unit axis: contact normal/tangent or
    /// joint axis).
    pub axis: [f32; 3],
    /// Penalty stiffness of the row.
    pub pen: f32,
    /// World lever arm `r` of this body side.
    pub lever: [f32; 3],
    /// Row force `f` (penalty × violation + dual).
    pub force: f32,
    /// Side sign (`+1.0` for body A, `-1.0` for body B).
    pub sign: f32,
    /// Explicit tail padding (not shader-visible: a visible `vec3<f32>`
    /// member would grow the WGSL span past the Rust size — see
    /// `#[wgsl(skip)]`).
    #[wgsl(skip)]
    _pad: [f32; 3],
}

impl GpuAvbdRow {
    /// Build a row input from engine-side row arguments. Pure (no device).
    pub fn new(axis: glam::Vec3, pen: f32, lever: glam::Vec3, force: f32, sign: f32) -> Self {
        Self {
            axis: axis.to_array(),
            pen,
            lever: lever.to_array(),
            force,
            sign,
            _pad: [0.0; 3],
        }
    }

    /// Build a pure angular row (no linear term), matching CPU
    /// `stamp_angular_row`. `axis` should already include side sign. `sign` is
    /// retained for layout compatibility and does not affect angular stamping.
    pub fn angular(axis: glam::Vec3, pen: f32, force: f32) -> Self {
        Self {
            axis: axis.to_array(),
            pen,
            lever: [0.0; 3],
            force,
            sign: 1.0,
            _pad: [1.0, 0.0, 0.0],
        }
    }

    /// Whether this row is pure angular rather than the usual linear+angular stamp.
    pub fn is_angular(&self) -> bool {
        self._pad[0] > GPU_BOOL_THRESHOLD
    }

    /// Inert row: zero penalty and force stamp nothing, so the kernel solves
    /// the bare inertial system (statics then report breakdown, see
    /// [`avbd_ldl_6x6_cpu`]).
    pub fn inert() -> Self {
        Self {
            axis: [0.0; 3],
            pen: 0.0,
            lever: [0.0; 3],
            force: 0.0,
            sign: 1.0,
            _pad: [0.0; 3],
        }
    }
}

/// One staged per-body system for the rung-2 device kernel: mass roster
/// entry + base 6-residual + contact row.
///
/// A single input array keeps the kernel at 3 storage buffers (systems in,
/// deltas + flags out) — inside the 4-storage-buffer downlevel limit that
/// one buffer per input would exceed. Layout: 16 (mass) + 32 (state) + 48
/// (row) = 96 bytes, all members 16-aligned (see the layout test).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
pub struct GpuAvbdSystem {
    /// Body-frame inertia diagonal + inverse mass.
    pub mass: GpuAvbdMass,
    /// Base 6-residual `(linear, angular)` the row-corrected solve starts from.
    pub state: GpuBodyState,
    /// The one stamped contact row.
    pub row: GpuAvbdRow,
}

impl GpuAvbdSystem {
    /// Pack one staged system from its parts. Pure (no device).
    pub fn new(mass: GpuAvbdMass, residual: [f32; SPATIAL_DOF], row: GpuAvbdRow) -> Self {
        Self {
            mass,
            state: GpuBodyState::from_residual(residual),
            row,
        }
    }
}

/// One rung-3 staged body for the multi-row device kernel: mass roster entry +
/// base 6-residual + a `[row_start, row_count)` range into a flattened row
/// buffer. Unlike rung-2 [`GpuAvbdSystem`], rows are not embedded per body.
#[repr(C, align(16))]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, WgslStruct)]
pub struct GpuAvbdMultiSystem {
    /// Body-frame inertia diagonal + inverse mass.
    pub mass: GpuAvbdMass,
    /// Constructor-tagged state: [`Self::from_residual`] stores a direct-test
    /// residual, while [`Self::from_body_state`] stores velocities for damping.
    pub state: GpuBodyState,
    /// First scalar row in the flattened row buffer (`f32` lane for WGSL).
    pub row_start: f32,
    /// Number of scalar rows for this body (`f32` lane for WGSL).
    pub row_count: f32,
    /// Sphere shape data the kernel needs for world levers: `[is_sphere,
    /// radius]`. It fills the two words `repr(C, align(16))` would otherwise
    /// leave as implicit padding before the first `vec4` (which `bytemuck::Pod`
    /// rejects). The full record is 160 bytes (40 words) including the pair,
    /// joint and solve ranges.
    pub shape: [f32; 2],
    /// Inertial target the residual is measured from (`xyz`, pad).
    ///
    /// The kernel rebuilds the residual each iteration as
    /// `m/dt²·(pos − inertial)`, so a device loop accumulates instead of
    /// re-solving the same linearisation `ITERS` times.
    pub inertial: [f32; 4],
    /// Inertial target orientation (`xyzw`).
    pub inertial_rot: [f32; 4],
    /// Step-start position (`xyz`, pad): the row linearisation point.
    pub pos0: [f32; 4],
    /// Step-start orientation (`xyzw`).
    pub rot0: [f32; 4],
    /// First contact pair of this body inside the scene's pair region.
    ///
    /// Pairs are CSR-indexed by body, so the kernel touches only its own
    /// constraints instead of scanning the scene. A pair owned by two bodies
    /// appears once in each body's range.
    pub pair_start: f32,
    /// Number of contact pairs this body owns.
    pub pair_count: f32,
    /// Word 0 is `solve_enabled`; word 1 is `state_kind` (0 = residual,
    /// 1 = body velocities). Scene-enabled uploads reject residual-tagged rows.
    /// Keeping the solve gate separate from mass preserves neighbour reduced mass.
    pub flags: [f32; 2],
    /// First entry of this body's CSR range in the scene's joint incidence
    /// list, exactly like [`Self::pair_start`] for contacts.
    pub joint_start: f32,
    /// Number of joints incident to this body.
    pub joint_count: f32,
    /// Trailing padding to the kernel's 40-word record.
    pub pad: [f32; 2],
}

impl GpuAvbdMultiSystem {
    /// Convert a rung-2 embedded-row system into multi-row form.
    ///
    /// `row_start` addresses `system.row` in the caller's flattened row buffer;
    /// the embedded rung-2 row is not copied automatically. Use `row_count = 0`
    /// for a bare inertial system or `1` when `system.row` is staged at
    /// `row_start`.
    // qual:api — public rung-2 compatibility conversion for low-level solver callers.
    pub fn from_system(system: GpuAvbdSystem, row_start: u32, row_count: u32) -> Self {
        Self::from_residual(
            system.mass,
            system.state.to_residual(),
            row_start,
            row_count,
        )
    }

    /// Pack a direct host-reference system whose state slot holds a residual.
    /// `row_start`/`row_count` address scalar [`GpuAvbdRow`]s in a separate
    /// flattened row buffer. Engine staging uses [`Self::from_body_state`].
    pub fn from_residual(
        mass: GpuAvbdMass,
        residual: [f32; SPATIAL_DOF],
        row_start: u32,
        row_count: u32,
    ) -> Self {
        Self {
            mass,
            state: GpuBodyState::from_residual(residual),
            row_start: row_start as f32,
            row_count: row_count as f32,
            shape: [0.0; 2],
            inertial: [0.0; VEC4_LANES],
            inertial_rot: [0.0, 0.0, 0.0, 1.0],
            pos0: [0.0; VEC4_LANES],
            rot0: [0.0, 0.0, 0.0, 1.0],
            pair_start: 0.0,
            pair_count: 0.0,
            flags: [1.0, 0.0],
            joint_start: 0.0,
            joint_count: 0.0,
            pad: [0.0; 2],
        }
    }

    /// Pack an engine system whose state slot holds actual body velocities for
    /// separated-contact damping. The residual is rebuilt from `inertial` and
    /// the live pose, not stored in this slot.
    #[must_use]
    pub fn from_body_state(
        mass: GpuAvbdMass,
        body: &RigidBody,
        row_start: u32,
        row_count: u32,
    ) -> Self {
        Self::from_residual(mass, [0.0; SPATIAL_DOF], row_start, row_count).with_body_state(body)
    }

    /// Exclude this body from solving without hiding its mass or geometry from
    /// neighbouring contact rows. The kernel leaves its pose and delta untouched.
    pub fn disable_solve(&mut self) {
        self.flags[0] = 0.0;
    }

    /// Attach the sphere data the kernel needs for world levers.
    #[must_use]
    pub fn with_shape(mut self, is_sphere: bool, radius: f32) -> Self {
        self.shape = [if is_sphere { 1.0 } else { 0.0 }, radius];
        self
    }

    /// Attach the body's velocities for separated-contact damping.
    ///
    /// The primal residual is rebuilt from `inertial` and the live pose, so
    /// `state` carries the actual body velocities instead.
    #[must_use]
    pub fn with_body_state(mut self, body: &RigidBody) -> Self {
        self.state = GpuBodyState::from_body(body);
        self.flags[1] = 1.0;
        self
    }

    /// Attach the linearisation targets the kernel rebuilds its residual from:
    /// the inertial pose (where the body is heading) and the step-start pose
    /// (where the rows were stamped).
    #[must_use]
    pub fn with_targets(
        mut self,
        inertial: [f32; 3],
        inertial_rot: [f32; 4],
        pos0: [f32; 3],
        rot0: [f32; 4],
    ) -> Self {
        self.inertial = [inertial[0], inertial[1], inertial[2], 0.0];
        self.inertial_rot = inertial_rot;
        self.pos0 = [pos0[0], pos0[1], pos0[2], 0.0];
        self.rot0 = rot0;
        self
    }

    /// Whether this record is a deformable particle vertex.
    pub fn is_particle(&self) -> bool {
        self.pad[0] as u32 == ornis_gpu_avbd::DOF_KIND_PARTICLE
    }

    /// Pack a deformable particle vertex (#350 M0).
    ///
    /// A particle is a vertex record like a rigid body: `inv_mass` in the mass
    /// roster (`0` pins it), velocity in the state slot, identity orientation,
    /// zero material anchors and `dof_kind = PARTICLE`. `shape` keeps
    /// `is_sphere = 1` and the particle contact radius, so the kernel's sphere
    /// branch measures the Taylor `c0` from the packed signed gap exactly like
    /// the CPU soft contact. `row_start`/`row_count` are filled with the
    /// particle's element CSR range by the engine staging (#350 M1); the bare
    /// constructor leaves them zero.
    #[must_use]
    pub fn from_particle(
        inv_mass: f32,
        radius: f32,
        velocity: [f32; 3],
        pos0: [f32; 3],
        inertial: [f32; 3],
    ) -> Self {
        Self {
            mass: GpuAvbdMass {
                inertia: [0.0; ANGULAR_OFFSET],
                inv_mass,
            },
            state: GpuBodyState::from_residual([
                velocity[0],
                velocity[1],
                velocity[2],
                0.0,
                0.0,
                0.0,
            ]),
            row_start: 0.0,
            row_count: 0.0,
            shape: [1.0, radius],
            inertial: [inertial[0], inertial[1], inertial[2], 0.0],
            inertial_rot: [0.0, 0.0, 0.0, 1.0],
            pos0: [pos0[0], pos0[1], pos0[2], 0.0],
            rot0: [0.0, 0.0, 0.0, 1.0],
            pair_start: 0.0,
            pair_count: 0.0,
            // State slot carries velocities (separated damper reads it); the
            // residual is rebuilt from `inertial` and the live pose. A pinned
            // particle (zero inverse mass) is gated off like a static body.
            flags: [if inv_mass > 0.0 { 1.0 } else { 0.0 }, 1.0],
            joint_start: 0.0,
            joint_count: 0.0,
            pad: [ornis_gpu_avbd::DOF_KIND_PARTICLE as f32, 0.0],
        }
    }
}

/// Lanes in one four-component vector or quaternion.
const VEC4_LANES: usize = 4;

/// `f32` words a pose occupies on the device: three position lanes, one pad
/// (16-byte alignment), four orientation lanes.
pub const POSE_LANES: u64 = 8;

/// Live pose of one body, staged into the multi solver's pose buffer.
///
/// The kernel integrates the solved delta into this pose, so a device loop can
/// run several sweeps from one submission — the next sweep reads what this one
/// wrote. It is a separate binding rather than a field of
/// [`GpuAvbdMultiSystem`] because a `WgslStruct` field must be a 2..4-lane
/// array, and the extra words would break that record's 16-byte size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuAvbdPose {
    /// World position.
    pub position: [f32; 3],
    /// Orientation quaternion `(x, y, z, w)`.
    pub orientation: [f32; 4],
}

impl GpuAvbdPose {
    /// Pack a body's live pose.
    #[must_use]
    pub fn new(position: [f32; 3], orientation: [f32; 4]) -> Self {
        Self {
            position,
            orientation,
        }
    }

    /// Words this record occupies in the pose buffer.
    pub const WORDS: u64 = POSE_LANES;

    /// Bytes per record.
    pub const STRIDE: u64 = Self::WORDS * 4;
}

/// Borrowed inputs for one device sweep with live contact-row construction.
///
/// Keeping these slices together prevents scene offsets and per-body pair ranges
/// from being passed for different staging snapshots.
pub struct GpuAvbdSceneInput<'a> {
    /// Per-body mass, metadata, solve gate and CSR ranges.
    pub systems: &'a [GpuAvbdMultiSystem],
    /// Host-stamped joint rows; contact rows are built from `scene`.
    pub rows: &'a [GpuAvbdRow],
    /// Live body poses integrated by the kernel.
    pub poses: &'a [GpuAvbdPose],
    /// Packed contact pairs and points referenced by `systems`.
    pub scene: &'a crate::gpu::GpuContactScene,
}

impl<'a> GpuAvbdSceneInput<'a> {
    /// Bundle one coherent staging snapshot.
    #[must_use]
    pub fn new(
        systems: &'a [GpuAvbdMultiSystem],
        rows: &'a [GpuAvbdRow],
        poses: &'a [GpuAvbdPose],
        scene: &'a crate::gpu::GpuContactScene,
    ) -> Self {
        Self {
            systems,
            rows,
            poses,
            scene,
        }
    }
}

/// Borrowed systems and poses for a sweep using an already uploaded scene.
///
/// This input deliberately has no second `scene` reference: the uploaded
/// [`GpuAvbdSceneId`] is the sole scene identity used by the staged path.
pub struct GpuAvbdStagedInput<'a> {
    /// Per-body mass, metadata, solve gate and CSR ranges.
    pub systems: &'a [GpuAvbdMultiSystem],
    /// Compatibility rows for scenes without packed joints. Packed joint
    /// records and contacts are assembled from the uploaded scene on the device.
    pub rows: &'a [GpuAvbdRow],
    /// Live body poses integrated by the kernel.
    pub poses: &'a [GpuAvbdPose],
}

impl<'a> GpuAvbdStagedInput<'a> {
    /// Bundle systems and poses for one staged scene token.
    #[must_use]
    pub fn new(
        systems: &'a [GpuAvbdMultiSystem],
        rows: &'a [GpuAvbdRow],
        poses: &'a [GpuAvbdPose],
    ) -> Self {
        Self {
            systems,
            rows,
            poses,
        }
    }
}

/// Borrowed systems and rows for one colour of a fused colour sweep.
///
/// Poses are staged once for the whole sweep, not per colour: every colour
/// integrates into the same pose buffer, so a per-colour pose copy would only
/// duplicate data (and invite the O(colours × bodies) equality check).
pub struct GpuAvbdColorInput<'a> {
    /// Per-body mass, metadata, solve gate and CSR ranges for this colour.
    pub systems: &'a [GpuAvbdMultiSystem],
    /// Scalar rows for this colour.
    pub rows: &'a [GpuAvbdRow],
    /// Compacted vertex list of this colour: the primal dispatch covers
    /// exactly these vertices (#350 M4). Empty keeps the identity dispatch
    /// over the whole roster.
    pub indices: &'a [u32],
}

impl<'a> GpuAvbdColorInput<'a> {
    /// Bundle one colour's systems and rows with an identity dispatch.
    #[must_use]
    pub fn new(systems: &'a [GpuAvbdMultiSystem], rows: &'a [GpuAvbdRow]) -> Self {
        Self {
            systems,
            rows,
            indices: &[],
        }
    }

    /// Bundle one colour's systems, rows and compacted vertex list.
    #[must_use]
    pub fn with_indices(
        systems: &'a [GpuAvbdMultiSystem],
        rows: &'a [GpuAvbdRow],
        indices: &'a [u32],
    ) -> Self {
        Self {
            systems,
            rows,
            indices,
        }
    }
}

/// Wall-clock split of one fused colour sweep.
///
/// Collected only by the profiling entry; the ordinary sweep does no timing.
#[derive(Clone, Copy, Debug, Default)]
pub struct GpuSweepProfile {
    /// Host staging: pose upload, per-colour metadata, uniform writes and
    /// command encoding (including queue writes).
    pub staging: std::time::Duration,
    /// Command submission and the device wait for the whole colour sequence.
    pub submit_wait: std::time::Duration,
    /// Mapping the `ok` flags and dual scene plus applying poses to bodies.
    pub readback_apply: std::time::Duration,
}

/// Wall-clock split of the device path inside [`crate::avbd::AvbdEngine::step`].
///
/// Accumulated across the whole step call when profiling is enabled; divide by
/// the step count for a per-step figure. Benchmarks only, not a production
/// metric.
#[derive(Clone, Copy, Debug, Default)]
pub struct GpuStepProfile {
    /// Host discovery, colouring, scene packing/upload and per-colour system
    /// staging, plus the solver-internal staging.
    pub host_staging: std::time::Duration,
    /// Command submission and device wait.
    pub submit_wait: std::time::Duration,
    /// Pose/dual readback and applying it to the host bodies.
    pub readback_apply: std::time::Duration,
    /// Deepest soft-contact penetration after the device sweep (m, `0` when
    /// no contact penetrates). Diagnostic: contact depth in the solved state.
    pub deepest_soft_penetration: f32,
}

/// Outer product of two 3-arrays (row-major): the same op
/// [`AvbdEngine::solve_body`] builds via `outer` before stamping.
fn outer3(a: [f32; 3], b: [f32; 3]) -> [[f32; 3]; 3] {
    [
        [a[0] * b[0], a[0] * b[1], a[0] * b[2]],
        [a[1] * b[0], a[1] * b[1], a[1] * b[2]],
        [a[2] * b[0], a[2] * b[1], a[2] * b[2]],
    ]
}

/// Stamp one AVBD constraint row into a 6x6 system: `nn = sign*axis`,
/// `t = r×nn`, outer-product Hessian plus force right-hand side.
///
/// Exact CPU mirror of the row math in `AvbdEngine::solve_body`'s
/// `stamp_row` (same ops in the same order — bit-identical on CPU); the
/// rung-2 kernel stamps the same row in the shader, pinned against this in
/// tolerance (never bit-identical by promise: device contraction may differ
/// ±1 ulp per op). Pure (no device) so unit tests pin it.
pub fn avbd_stamp_row_cpu(
    lhs: &mut [[f32; SPATIAL_DOF]; SPATIAL_DOF],
    rhs: &mut [f32; SPATIAL_DOF],
    axis: [f32; ANGULAR_OFFSET],
    pen: f32,
    force: f32,
    lever: [f32; ANGULAR_OFFSET],
    sign: f32,
) {
    let axis = glam::Vec3::from_array(axis);
    let r = glam::Vec3::from_array(lever);
    let nn = sign * axis;
    let t = r.cross(nn);
    let nn = [nn.x, nn.y, nn.z];
    let t = [t.x, t.y, t.z];
    let o_nn = outer3(nn, nn);
    let o_tt = outer3(t, t);
    let o_nt = outer3(nn, t);
    for x in 0..ANGULAR_OFFSET {
        for y in 0..ANGULAR_OFFSET {
            lhs[x][y] += pen * o_nn[x][y];
            lhs[ANGULAR_OFFSET + x][ANGULAR_OFFSET + y] += pen * o_tt[x][y];
            lhs[x][ANGULAR_OFFSET + y] += pen * o_nt[x][y];
            lhs[ANGULAR_OFFSET + x][y] += pen * o_nt[y][x];
        }
    }
    rhs[0] += force * nn[0];
    rhs[1] += force * nn[1];
    rhs[2] += force * nn[2];
    rhs[ANGULAR_OFFSET] += force * t[0];
    rhs[ANGULAR_OFFSET + 1] += force * t[1];
    rhs[ANGULAR_OFFSET + 2] += force * t[2];
}

/// Stamp a pure angular row, mirroring `AvbdEngine::stamp_angular_row`.
pub fn avbd_stamp_angular_row_cpu(
    lhs: &mut [[f32; SPATIAL_DOF]; SPATIAL_DOF],
    rhs: &mut [f32; SPATIAL_DOF],
    axis: [f32; ANGULAR_OFFSET],
    pen: f32,
    force: f32,
) {
    let o = outer3(axis, axis);
    for x in 0..ANGULAR_OFFSET {
        for y in 0..ANGULAR_OFFSET {
            lhs[ANGULAR_OFFSET + x][ANGULAR_OFFSET + y] += pen * o[x][y];
        }
        rhs[ANGULAR_OFFSET + x] += force * axis[x];
    }
}

/// Dense 6x6 LDL with breakdown signal.
///
/// Mirrors [`solve_6x6`] exactly (`Some(x)` ↔ `(x, true)`); WGSL has no
/// `Option`, so the device kernel reports the same outcome as an `ok` flag
/// into its `avbd_ok` buffer (`1.0` solved, `0.0` breakdown with a zeroed
/// delta — statics and sleepers carry no correction). Pure (no device).
pub fn avbd_ldl_6x6_cpu(
    lhs: [[f32; SPATIAL_DOF]; SPATIAL_DOF],
    rhs: [f32; SPATIAL_DOF],
) -> ([f32; SPATIAL_DOF], bool) {
    match solve_6x6(lhs, rhs) {
        Some(x) => (x, true),
        None => ([0.0; SPATIAL_DOF], false),
    }
}

/// CPU reference staging for the rung-2 device dispatch: per body, assemble
/// the lumped inertial Hessian diagonal ([`avbd_inertial_hessian_diag`],
/// same approximation as rung 1), stamp that body's [`GpuAvbdRow`] and solve the dense system ([`avbd_ldl_6x6_cpu`]) — exactly what `cs_main_row`
/// computes per invocation. The device path validates against this in
/// tolerance, per member plus the breakdown flag, never bit-identical.
/// Returns `None` only on a bodies/rhs/rows length mismatch.
///
/// # Residual sign (behaviour change, rung 2)
///
/// The system is solved with the **negated** residual, because that is what
/// `AvbdEngine::solve_body` does (`solve_6x6(lhs, -rhs)`): the primal step is
/// the Newton correction against the assembled residual, not a solve of
/// `lhs · dx = rhs`. The first rung-2 release solved the un-negated form in
/// both the kernel and this reference, so they agreed on a delta with the
/// wrong sign; the error only showed up once an engine-level test compared a
/// trajectory against the CPU path. Both sides are corrected here, and
/// `avbd_multi_sweep_matches_solve_body_delta` pins the result against
/// `solve_body` itself rather than against the kernel's own mirror.
pub fn avbd_stage_contact_solve(
    bodies: &[RigidBody],
    rhs: &[[f32; SPATIAL_DOF]],
    rows: &[GpuAvbdRow],
    dt: f32,
) -> Option<Vec<([f32; SPATIAL_DOF], bool)>> {
    if bodies.len() != rhs.len() || bodies.len() != rows.len() {
        return None;
    }
    bodies
        .iter()
        .zip(rhs.iter())
        .zip(rows.iter())
        .map(|((b, r), row)| {
            let m = GpuAvbdMass::from_body(b);
            let diag = avbd_inertial_hessian_diag(m.inv_mass, m.inertia, dt);
            let mut lhs = [[0.0f32; SPATIAL_DOF]; SPATIAL_DOF];
            for (i, row_lhs) in lhs.iter_mut().enumerate() {
                row_lhs[i] = diag[i];
            }
            let mut full_rhs = *r;
            avbd_stamp_row_cpu(
                &mut lhs,
                &mut full_rhs,
                row.axis,
                row.pen,
                row.force,
                row.lever,
                row.sign,
            );
            // `solve_body` solves `h · dx = -rhs`; mirror the sign exactly.
            Some(avbd_ldl_6x6_cpu(lhs, full_rhs.map(|v| -v)))
        })
        .collect()
}

/// Rung-3 entry point of the translated module.
pub const AVBD_MULTI_ENTRY: &str = "cs_main_multi";

/// Number of bytes per staged rung-3 GPU AVBD system.
pub const GPU_AVBD_MULTI_SYSTEM_STRIDE: u64 = std::mem::size_of::<GpuAvbdMultiSystem>() as u64;
/// Number of bytes per scalar [`GpuAvbdRow`].
pub const GPU_AVBD_ROW_STRIDE: u64 = std::mem::size_of::<GpuAvbdRow>() as u64;

/// Rung-3 kernel WGSL: inertial Hessian, any number of stamped scalar rows per
/// body and dense 6x6 LDL, translated from Rust through our LLVM IR
/// (`crates/gpu-avbd`, artifact `avbd_multi_generated.wgsl`). Pure (no device).
pub fn avbd_multi_wgsl() -> String {
    include_str!("avbd_multi_generated.wgsl").to_owned()
}

/// CPU reference staging for the rung-3 multi-row device dispatch. Mirrors
/// `cs_main_multi`: per body, assemble the inertial block (linear diagonal
/// plus the full world-space angular tensor `R·diag(I)·Rᵀ/dt²`), stamp
/// every scalar row in `[row_start, row_start + row_count)`, solve dense 6x6.
/// Returns `None` if a row range escapes `rows`.
pub fn avbd_stage_multi_solve(
    systems: &[GpuAvbdMultiSystem],
    rows: &[GpuAvbdRow],
    poses: &[GpuAvbdPose],
    dt: f32,
) -> Option<Vec<([f32; SPATIAL_DOF], bool)>> {
    systems
        .iter()
        .enumerate()
        .map(|(i, system)| {
            let pose = poses.get(i).copied().unwrap_or(GpuAvbdPose {
                position: [0.0; 3],
                orientation: [0.0, 0.0, 0.0, 1.0],
            });
            avbd_stage_multi_solve_one(system, pose, rows, dt)
        })
        .collect()
}

/// Residual the kernel assembles from the live pose:
/// `m/dt²·(pos − inertial)` and `I⁻¹/dt²·rotvec(q, q_inertial)`.
///
/// Mirrors `cs_main_multi`. The staged `system.state` is no longer the residual
/// — the kernel rebuilds it every iteration so batched dispatches accumulate.
fn device_residual(system: &GpuAvbdMultiSystem, pose: &GpuAvbdPose, dt: f32) -> [f32; SPATIAL_DOF] {
    let dt2 = dt * dt;
    let m_dt2 = if system.mass.inv_mass > 0.0 {
        1.0 / system.mass.inv_mass / dt2
    } else {
        0.0
    };
    let mut out = [0.0f32; SPATIAL_DOF];
    for (lane, slot) in out.iter_mut().take(ANGULAR_OFFSET).enumerate() {
        *slot = m_dt2 * (pose.position[lane] - system.inertial[lane]);
    }
    let q = glam::Quat::from_xyzw(
        pose.orientation[0],
        pose.orientation[1],
        pose.orientation[2],
        pose.orientation[3],
    );
    let qi = glam::Quat::from_xyzw(
        system.inertial_rot[0],
        system.inertial_rot[1],
        system.inertial_rot[2],
        system.inertial_rot[3],
    );
    let spin = crate::avbd::quat_diff_vec(q, qi);
    // `R·(I ⊙ (Rᵀ·v))` — the world inertia applied without forming the matrix.
    let local = q.inverse() * spin;
    let scaled = glam::Vec3::new(
        local.x * system.mass.inertia[0],
        local.y * system.mass.inertia[1],
        local.z * system.mass.inertia[2],
    );
    let angular = q * scaled;
    let inv_dt2 = if dt2 > 0.0 { 1.0 / dt2 } else { 0.0 };
    let angular = angular.to_array();
    for (lane, value) in angular.iter().enumerate() {
        out[ANGULAR_OFFSET + lane] = value * inv_dt2;
    }
    out
}

/// CPU reference for one rung-3 multi-row body.
fn avbd_stage_multi_solve_one(
    system: &GpuAvbdMultiSystem,
    pose: GpuAvbdPose,
    rows: &[GpuAvbdRow],
    dt: f32,
) -> Option<([f32; SPATIAL_DOF], bool)> {
    let start = system.row_start as usize;
    let count = system.row_count as usize;
    let end = start.checked_add(count)?;
    if end > rows.len() {
        return None;
    }
    let diag = avbd_inertial_hessian_diag(system.mass.inv_mass, system.mass.inertia, dt);
    let mut lhs = [[0.0f32; SPATIAL_DOF]; SPATIAL_DOF];
    for (i, row_lhs) in lhs.iter_mut().enumerate().take(ANGULAR_OFFSET) {
        row_lhs[i] = diag[i];
    }
    // Angular block `R·diag(I)·Rᵀ/dt²` from the live orientation, exactly as
    // `solve_body` assembles it: the body-frame diagonal alone misses the
    // coupling between angular axes of a rotated non-isotropic body.
    let dt2 = dt * dt;
    if dt2.is_finite() && dt2 > DEGENERATE_EPS {
        let q = glam::Quat::from_xyzw(
            pose.orientation[0],
            pose.orientation[1],
            pose.orientation[2],
            pose.orientation[3],
        );
        let iw = world_inertia(glam::Vec3::from_array(system.mass.inertia), q);
        for a in 0..ANGULAR_OFFSET {
            for b in 0..ANGULAR_OFFSET {
                lhs[ANGULAR_OFFSET + a][ANGULAR_OFFSET + b] = iw[a][b] / dt2;
            }
        }
    }
    let mut full_rhs = device_residual(system, &pose, dt);
    for row in &rows[start..end] {
        if row.is_angular() {
            avbd_stamp_angular_row_cpu(&mut lhs, &mut full_rhs, row.axis, row.pen, row.force);
        } else {
            avbd_stamp_row_cpu(
                &mut lhs,
                &mut full_rhs,
                row.axis,
                row.pen,
                row.force,
                row.lever,
                row.sign,
            );
        }
    }
    // `solve_body` solves `h · dx = -rhs`; mirror the sign exactly.
    Some(avbd_ldl_6x6_cpu(lhs, full_rhs.map(|v| -v)))
}

/// Rung-2 entry point of the translated module.
pub const AVBD_ROW_ENTRY: &str = "cs_main_row";

/// Rung-2 kernel WGSL: the inertial Hessian, one stamped contact row and the
/// dense 6x6 LDL, translated from Rust through LLVM IR (`crates/gpu-avbd`,
/// artifact `avbd_row_generated.wgsl`). Pure (no device) so tests pin it
/// without an adapter.
pub fn avbd_row_wgsl() -> String {
    include_str!("avbd_row_generated.wgsl").to_owned()
}

// ---------------------------------------------------------------------------
// Rung-2 device solver: buffers + pipeline over `cs_main_row`
// ---------------------------------------------------------------------------

/// Number of bytes per staged GPU AVBD system (see [`GpuAvbdSystem`]; same
/// compile-time layout check as the body/batch strides).
pub const GPU_AVBD_SYSTEM_STRIDE: u64 = std::mem::size_of::<GpuAvbdSystem>() as u64;

/// Rung-2 GPU AVBD solver: dispatches `cs_main_row` over staged
/// per-body systems ([`GpuAvbdSystem`]: mass roster + base residual + one
/// contact row) and reads back the dense-LDL delta plus the breakdown flag
/// per body.
///
/// This is a linear-system device path, not an engine step: discovery,
/// multi-row manifolds and iteration stay host-side (rung 3), so no
/// [`AvbdEngine`] holds one. It is a **test-only reference kernel**:
/// engine stepping attaches [`WgpuAvbdMultiSolver`] instead, and
/// [`GpuAvbdDispatch::step_avbd`] is not implemented here. This solver's
/// own [`WgpuAvbdSolver::runs_on_device`] returns `true`: it really
/// dispatches, proven by the device round-trip test against
/// [`avbd_stage_contact_solve`] in tolerance per member plus the flag.
pub struct WgpuAvbdSolver {
    device: std::sync::Arc<wgpu::Device>,
    queue: std::sync::Arc<wgpu::Queue>,
    pipeline: wgpu::ComputePipeline,
    bind_group: wgpu::BindGroup,
    sys_buf: wgpu::Buffer,
    delta_buf: wgpu::Buffer,
    ok_buf: wgpu::Buffer,
    count_buf: wgpu::Buffer,
    dt_buf: wgpu::Buffer,
    readback_delta: wgpu::Buffer,
    readback_ok: wgpu::Buffer,
    /// Buffer-size bound for one dispatch (not a physics bound — mirrors
    /// the [`GpuAvbdStub`] / `GpuSequentialImpulse` caps).
    pub max_bodies: usize,
}

impl WgpuAvbdSolver {
    /// Create a solver attached to the given wgpu context. `max_bodies`
    /// must cover the staged systems.
    pub fn new(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        max_bodies: usize,
    ) -> Self {
        let source = avbd_row_wgsl();
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("physics_avbd_row"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let storage = |binding: u32, read_only: bool| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let uniform = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("physics_avbd_row_bgl"),
            entries: &[
                storage(0, true),
                storage(1, false),
                storage(2, false),
                uniform(BINDING_COUNT),
                uniform(BINDING_DT),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("physics_avbd_row_layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("physics_avbd_row_pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(AVBD_ROW_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });

        let cap = max_bodies.next_power_of_two().max(MIN_BUFFER_CAP) as u64;
        let storage_buf = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let sys_buf = storage_buf("physics_avbd_systems", cap * GPU_AVBD_SYSTEM_STRIDE);
        let delta_buf = storage_buf("physics_avbd_delta", cap * super::GPU_BODY_STRIDE);
        let ok_buf = storage_buf("physics_avbd_ok", cap * F32_BYTES);
        let uniform_buf = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: UNIFORM_BLOCK_BYTES,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let count_buf = uniform_buf("physics_avbd_count");
        let dt_buf = uniform_buf("physics_avbd_dt");
        let readback = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let readback_delta = readback("physics_avbd_delta_readback", cap * super::GPU_BODY_STRIDE);
        let readback_ok = readback("physics_avbd_ok_readback", cap * F32_BYTES);

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("physics_avbd_row_bg"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: sys_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: delta_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: ok_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: BINDING_COUNT,
                    resource: count_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: BINDING_DT,
                    resource: dt_buf.as_entire_binding(),
                },
            ],
        });

        Self {
            device,
            queue,
            pipeline,
            bind_group,
            sys_buf,
            delta_buf,
            ok_buf,
            count_buf,
            dt_buf,
            readback_delta,
            readback_ok,
            max_bodies,
        }
    }

    /// Whether dispatch touches the device. Always `true`: [`solve`](Self::solve)
    /// records and submits a real compute pass (proven by the device
    /// round-trip test, skipped only where no adapter exists).
    pub fn runs_on_device(&self) -> bool {
        true
    }

    /// Upload staged per-body systems ([`GpuAvbdSystem`]: mass roster entry,
    /// base residual, contact row). The slice must fit `max_bodies`; the
    /// buffer tail is zeroed so stale systems never leak into a shorter
    /// dispatch.
    pub fn upload(&self, systems: &[GpuAvbdSystem]) {
        assert!(
            systems.len() <= self.max_bodies,
            "staged {} systems exceed max_bodies {}",
            systems.len(),
            self.max_bodies
        );
        let mut data = vec![GpuAvbdSystem::zeroed(); self.max_bodies];
        data[..systems.len()].copy_from_slice(systems);
        self.queue
            .write_buffer(&self.sys_buf, 0, bytemuck::cast_slice(&data));
    }

    /// Dispatch the row kernel over the first `count` staged systems with
    /// timestep `dt`, then block until the pass completes. No-op for
    /// `count == 0`.
    pub fn solve(&self, count: u32, dt: f32) {
        if count == 0 {
            return;
        }
        assert!(
            usize::try_from(count).unwrap_or(usize::MAX) <= self.max_bodies,
            "solve count {count} exceeds max_bodies {}",
            self.max_bodies
        );
        self.queue
            .write_buffer(&self.count_buf, 0, bytemuck::cast_slice(&[count, 0, 0, 0]));
        self.queue
            .write_buffer(&self.dt_buf, 0, bytemuck::cast_slice(&[dt, 0.0, 0.0, 0.0]));
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_row"),
            });
        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("physics_avbd_row_pass"),
                timestamp_writes: None,
            });
            cpass.set_pipeline(&self.pipeline);
            cpass.set_bind_group(0, &self.bind_group, &[]);
            cpass.dispatch_workgroups(count.div_ceil(MIN_BUFFER_CAP as u32), 1, 1);
        }
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
    }

    /// Download the per-body deltas and breakdown flags (`1.0` solved,
    /// `0.0` breakdown). Returns `max_bodies` entries; only the first
    /// `count` dispatched ones are meaningful.
    ///
    /// Fallible path: both `map_async` outcomes are awaited through a
    /// channel (same pattern as
    /// [`GpuSequentialImpulse::try_download_bodies`](crate::gpu::GpuSequentialImpulse::try_download_bodies))
    /// instead of fire-and-forget closures. If the second mapping fails after the
    /// first succeeded, the first buffer is unmapped before returning, so
    /// the persistent readback buffers stay reusable for the next download.
    ///
    /// # Errors
    ///
    /// [`GpuDispatchError`] when either device mapping or either
    /// mapped-range view fails. The numeric path is unchanged on success.
    pub fn try_download(&self) -> Result<(Vec<GpuBodyState>, Vec<f32>), GpuDispatchError> {
        let delta_size = self.max_bodies as u64 * super::GPU_BODY_STRIDE;
        let ok_size = self.max_bodies as u64 * F32_BYTES;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_row_dl"),
            });
        encoder.copy_buffer_to_buffer(&self.delta_buf, 0, &self.readback_delta, 0, delta_size);
        encoder.copy_buffer_to_buffer(&self.ok_buf, 0, &self.readback_ok, 0, ok_size);
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        let delta_slice = self.readback_delta.slice(..);
        let ok_slice = self.readback_ok.slice(..);
        super::await_map(&self.device, &delta_slice)?;
        if let Err(e) = super::await_map(&self.device, &ok_slice) {
            self.readback_delta.unmap();
            return Err(e);
        }
        match (delta_slice.get_mapped_range(), ok_slice.get_mapped_range()) {
            (Ok(delta_mapped), Ok(ok_mapped)) => {
                let deltas: Vec<GpuBodyState> = bytemuck::cast_slice(&delta_mapped).to_vec();
                drop(delta_mapped);
                self.readback_delta.unmap();
                let oks: Vec<f32> = bytemuck::cast_slice(&ok_mapped).to_vec();
                drop(ok_mapped);
                self.readback_ok.unmap();
                Ok((deltas, oks))
            }
            (Ok(delta_mapped), Err(e)) => {
                drop(delta_mapped);
                self.readback_delta.unmap();
                Err(e.into())
            }
            (Err(e), Ok(ok_mapped)) => {
                drop(ok_mapped);
                self.readback_ok.unmap();
                Err(e.into())
            }
            (Err(e), Err(_)) => Err(e.into()),
        }
    }

    /// Download the per-body deltas and breakdown flags (`1.0` solved,
    /// `0.0` breakdown). Returns `max_bodies` entries; only the first
    /// `count` dispatched ones are meaningful.
    ///
    /// Legacy wrapper over [`try_download`](Self::try_download): panics on
    /// a device mapping failure — the same failure class the old code
    /// surfaced as a `get_mapped_range` panic (numeric path unchanged).
    pub fn download(&self) -> (Vec<GpuBodyState>, Vec<f32>) {
        self.try_download()
            .unwrap_or_else(|_| (Vec::new(), Vec::new()))
    }
}

// ---------------------------------------------------------------------------
// Rung-3 device solver: multi-row systems over `cs_main_multi`
// ---------------------------------------------------------------------------

/// Bind-group slot for per-body solve status flags in `cs_main_multi`.
const MULTI_BINDING_OK: u32 = 3;
/// Bind-group slot for the body-count uniform in `cs_main_multi`.
const MULTI_BINDING_COUNT: u32 = 4;
/// Bind-group slot for the dt uniform in `cs_main_multi`.
const MULTI_BINDING_DT: u32 = 5;
/// Bind-group slot for the pose buffer the kernel integrates.
const MULTI_BINDING_POSES: u32 = 6;
/// Bind-group slot for the packed contact scene (pairs then points).
const MULTI_BINDING_SCENE: u32 = 7;
/// Bind-group slot for the per-colour vertex index list (#350 M4).
const MULTI_BINDING_INDICES: u32 = 8;
/// Out-of-roster vertex the index list pads its dispatch tail with: the kernel
/// rejects it with the ordinary bounds check, so no lane branches on the list
/// length. Exact in `f32` and above any real roster index.
const INDEX_LIST_SENTINEL: u32 = (super::avbd_scene::F32_EXACT_MAX - 1) as u32;
/// Storage buffers the multi-row shader requires in one shader stage.
pub const MULTI_REQUIRED_STORAGE_BUFFERS: u32 = 7;
/// Maximum colour slots in one fused iteration before a typed capacity fallback.
///
/// Accepted limit: a graph needing more than 64 colours is declined with
/// [`GpuDispatchError::CapacityExceeded`] (`resource: "colour slots"`) and the
/// step keeps the CPU sweep with reason `Capacity`. Greedy colouring of real
/// scenes stays far below this, and every slot costs a bind-group slot, so the
/// cap is not grown without a measured need.
const MAX_COLOR_SLOTS: usize = 64;

/// Opaque identity of one scene upload generation in a multi-row solver.
///
/// Staged sweeps and contact-dual updates consume this `(solver, generation)`
/// token instead of re-hashing scene words. It authorizes mutation and readback
/// of that upload; it is not an immutable content fingerprint. Tokens from
/// another solver or an earlier upload are rejected before dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuAvbdSceneId {
    solver: u64,
    generation: u64,
    points_off: u32,
    pairs: usize,
}

#[derive(Clone, Copy)]
pub(super) struct SceneMetadata {
    id: GpuAvbdSceneId,
    pairs: usize,
    points: usize,
    points_off: u32,
    joints: usize,
    joints_off: u32,
    elements_off: u32,
    elements: u32,
    /// Word offset of the weighted contact side list (#350 M4).
    sides_off: u32,
    /// Weighted participant entries in the side list.
    sides: u32,
    words: usize,
}

/// Validated identity and endpoint index of one uploaded scene snapshot.
#[derive(Clone, Debug)]
struct StagedScene {
    id: GpuAvbdSceneId,
    endpoints: Vec<(u32, u32)>,
    /// Per joint, the endpoint pairs its row acts on: one pair for an ordinary
    /// joint, both coordinated joints' pairs for a gear.
    joint_endpoints: Vec<Vec<(u32, u32)>>,
    /// Immutable pair words retained so dual-state readback can rebuild a scene.
    pair_words: Vec<f32>,
    points: usize,
    joints: usize,
    joints_off: u32,
    /// Length of the CSR body→joint incidence list.
    joint_incidence: usize,
    /// The incidence entries themselves (joint indices), for range validation.
    joint_incidence_words: Vec<f32>,
    /// Element-region offset in the uploaded scene.
    elements_off: u32,
    /// Element records in the uploaded scene.
    elements: u32,
    /// Weighted contact side entries (`[vertex, weight]` words), from the side
    /// region offset to the element region.
    side_words: Vec<f32>,
    /// Per element, the vertex indices its record references (validated).
    element_vertices: Vec<Vec<u32>>,
    /// The CSR vertex→element incidence entries themselves, for range
    /// validation.
    element_incidence_words: Vec<f32>,
    /// Length of the CSR vertex→element incidence list.
    element_incidence: usize,
    /// Word offset of the weighted contact side list.
    sides_off: u32,
    /// Weighted participant entries.
    sides: u32,
    words: usize,
}

/// Whether a scene upload may keep the device's immutable pair region.
///
/// The pair records are the only scene words no kernel ever writes (the dual
/// kernel mutates points and joint records from the point-region offset
/// onward), so the device copy is exactly the previous upload's prefix. An
/// upload decides between the two variants by bitwise comparison of that
/// prefix; anything else is invalidated and written from word 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScenePrefix {
    /// No previous upload, or the packed pair region changed.
    Invalidated,
    /// Pair region bit-identical to the device copy: write the mutable tail only.
    Reused,
}

impl ScenePrefix {
    fn decide(previous: Option<&StagedScene>, next: &StagedScene) -> Self {
        match previous {
            Some(previous) if previous.prefix_matches(next) => Self::Reused,
            _ => Self::Invalidated,
        }
    }
}

impl StagedScene {
    /// Whether the new snapshot's pair region is bit-identical to this one.
    ///
    /// Length and content are both checked: `points_off` is the prefix length,
    /// and the pair words are the uploaded prefix itself.
    fn prefix_matches(&self, next: &Self) -> bool {
        self.id.points_off == next.id.points_off && self.pair_words == next.pair_words
    }
}

fn staged_joint_endpoints(
    scene: &crate::gpu::GpuContactScene,
) -> Result<Vec<Vec<(u32, u32)>>, GpuDispatchError> {
    let mut endpoints = Vec::with_capacity(scene.joints);
    for joint in 0..scene.joints {
        let malformed = || {
            GpuDispatchError::SceneLayout(crate::gpu::GpuContactSceneError::MalformedJoint {
                joint,
            })
        };
        let base = joint
            .checked_mul(crate::gpu::JOINT_WORDS)
            .and_then(|offset| offset.checked_add(scene.joints_off))
            .ok_or_else(&malformed)?;
        let a = scene
            .words
            .get(base + crate::gpu::JOINT_A)
            .copied()
            .ok_or_else(&malformed)?;
        let b = scene
            .words
            .get(base + crate::gpu::JOINT_B)
            .copied()
            .ok_or_else(&malformed)?;
        let mut segments = vec![(
            super::avbd_scene::exact_u32(a).ok_or_else(&malformed)?,
            super::avbd_scene::exact_u32(b).ok_or_else(&malformed)?,
        )];
        // A gear's row acts on the union of both coordinated joints'
        // endpoints; record both pairs so incidence validation can check them.
        let kind = scene
            .words
            .get(base + ornis_gpu_avbd::SCENE_JOINT_KIND as usize)
            .copied()
            .ok_or_else(&malformed)?;
        if kind as u32 == ornis_gpu_avbd::JOINT_KIND_GEAR {
            for side in 0..2 {
                let referenced = scene
                    .words
                    .get(base + ornis_gpu_avbd::SCENE_JOINT_GB as usize + side)
                    .copied()
                    .and_then(super::avbd_scene::exact_u32)
                    .filter(|referenced| (*referenced as usize) < scene.joints)
                    .ok_or_else(&malformed)?;
                let rbase = (referenced as usize)
                    .checked_mul(crate::gpu::JOINT_WORDS)
                    .and_then(|offset| offset.checked_add(scene.joints_off))
                    .filter(|offset| *offset < scene.words.len())
                    .ok_or_else(&malformed)?;
                let ra = scene
                    .words
                    .get(rbase + crate::gpu::JOINT_A)
                    .copied()
                    .and_then(super::avbd_scene::exact_u32)
                    .ok_or_else(&malformed)?;
                let rb = scene
                    .words
                    .get(rbase + crate::gpu::JOINT_B)
                    .copied()
                    .and_then(super::avbd_scene::exact_u32)
                    .ok_or_else(&malformed)?;
                segments.push((ra, rb));
            }
        }
        endpoints.push(segments);
    }
    if scene.joints_off > scene.words.len() {
        return Err(crate::gpu::GpuContactSceneError::MalformedPointRegion {
            points_off: scene.joints_off,
            words: scene.words.len(),
        }
        .into());
    }
    Ok(endpoints)
}

impl StagedScene {
    fn new(
        scene: &crate::gpu::GpuContactScene,
        solver: u64,
        generation: u64,
    ) -> Result<Self, GpuDispatchError> {
        let endpoints = staged_pair_endpoints(scene)?;
        let joints_off = scene.joints_off_u32()?;
        let joint_endpoints = staged_joint_endpoints(scene)?;
        let points_off = scene.points_off_u32()?;
        let tail = staged_element_tail(scene)?;
        let joint_records_end = scene
            .joints
            .checked_mul(crate::gpu::JOINT_WORDS)
            .and_then(|words| scene.joints_off.checked_add(words))
            .ok_or(crate::gpu::GpuContactSceneError::MalformedElementRegion {
                elements_off: scene.elements_off,
                words: scene.words.len(),
            })?;
        if (tail.elements_off as usize) < joint_records_end {
            return Err(crate::gpu::GpuContactSceneError::MalformedElementRegion {
                elements_off: scene.elements_off,
                words: scene.words.len(),
            }
            .into());
        }
        let elements_off = tail.elements_off;
        let elements = tail.elements;
        let pair_words = scene
            .words
            .get(..scene.points_off)
            .ok_or(crate::gpu::GpuContactSceneError::MalformedPointRegion {
                points_off: scene.points_off,
                words: scene.words.len(),
            })?
            .to_vec();
        Ok(Self {
            id: GpuAvbdSceneId {
                solver,
                generation,
                points_off,
                pairs: scene.pairs,
            },
            endpoints,
            joint_endpoints,
            pair_words,
            points: scene.points,
            joints: scene.joints,
            joints_off,
            joint_incidence: scene.joint_incidence,
            joint_incidence_words: scene
                .words
                .get(scene.joint_incidence_off..)
                .unwrap_or_default()
                .to_vec(),
            elements_off,
            elements,
            side_words: scene
                .words
                .get(scene.sides_off..scene.elements_off)
                .unwrap_or_default()
                .to_vec(),
            element_vertices: tail.element_vertices,
            element_incidence_words: tail.element_incidence_words,
            element_incidence: tail.element_incidence,
            sides_off: u32::try_from(scene.sides_off).map_err(|_| {
                crate::gpu::GpuContactSceneError::IndexOverflow {
                    field: "sides_off",
                    value: scene.sides_off,
                }
            })?,
            sides: u32::try_from(scene.sides).map_err(|_| {
                crate::gpu::GpuContactSceneError::IndexOverflow {
                    field: "sides",
                    value: scene.sides,
                }
            })?,
            words: scene.words.len(),
        })
    }
}

/// Exact endpoint indices of every packed pair record.
fn staged_pair_endpoints(
    scene: &crate::gpu::GpuContactScene,
) -> Result<Vec<(u32, u32)>, GpuDispatchError> {
    let mut endpoints = Vec::with_capacity(scene.pairs);
    for pair in 0..scene.pairs {
        let malformed = || {
            GpuDispatchError::SceneLayout(crate::gpu::GpuContactSceneError::MalformedPair { pair })
        };
        let base = pair
            .checked_mul(crate::gpu::PAIR_WORDS)
            .ok_or_else(&malformed)?;
        let a = scene
            .words
            .get(base + crate::gpu::PAIR_A)
            .copied()
            .ok_or_else(&malformed)?;
        let b = scene
            .words
            .get(base + crate::gpu::PAIR_B)
            .copied()
            .ok_or_else(&malformed)?;
        endpoints.push((
            super::avbd_scene::exact_u32(a).ok_or_else(&malformed)?,
            super::avbd_scene::exact_u32(b).ok_or_else(&malformed)?,
        ));
    }
    Ok(endpoints)
}

/// Validated element tail of a packed scene.
struct ElementTail {
    elements_off: u32,
    elements: u32,
    /// Per element, the vertex indices its record references.
    element_vertices: Vec<Vec<u32>>,
    /// CSR incidence entries (element indices), validated as exact `u32`.
    element_incidence_words: Vec<f32>,
    element_incidence: usize,
}

/// Validate the element tail of the scene and convert its `u32` slots.
///
/// The region is a tail of fixed-size records (#350): records start at
/// `elements_off`, are followed by the vertex→element incidence list, and end
/// at the scene end. Only ported kinds are accepted; an unported kind declines
/// the whole step instead of silently dropping rows.
fn staged_element_tail(
    scene: &crate::gpu::GpuContactScene,
) -> Result<ElementTail, GpuDispatchError> {
    let elements_off = scene.elements_off_u32()?;
    let elements = u32::try_from(scene.elements).map_err(|_| {
        crate::gpu::GpuContactSceneError::IndexOverflow {
            field: "elements",
            value: scene.elements,
        }
    })?;
    let records_end = scene
        .elements
        .checked_mul(ornis_gpu_avbd::SCENE_ELEMENT_WORDS as usize)
        .and_then(|extra| scene.elements_off.checked_add(extra))
        .filter(|end| *end <= scene.words.len())
        .ok_or(crate::gpu::GpuContactSceneError::MalformedElementRegion {
            elements_off: scene.elements_off,
            words: scene.words.len(),
        })?;
    let mut element_vertices = Vec::with_capacity(scene.elements);
    for element in 0..scene.elements {
        let base = scene.elements_off + element * super::avbd_scene::ELEMENT_WORDS;
        let word = |offset: usize| {
            scene.words.get(base + offset).copied().ok_or(
                crate::gpu::GpuContactSceneError::MalformedElementRegion {
                    elements_off: scene.elements_off,
                    words: scene.words.len(),
                },
            )
        };
        let kind = super::avbd_scene::exact_u32(word(super::avbd_scene::ELEMENT_KIND)?).ok_or(
            crate::gpu::GpuContactSceneError::MalformedElementRegion {
                elements_off: scene.elements_off,
                words: scene.words.len(),
            },
        )?;
        if !ornis_gpu_avbd::element_kind_ported(kind) {
            return Err(
                crate::gpu::GpuContactSceneError::UnsupportedElementKind { element, kind }.into(),
            );
        }
        let vertex_count =
            super::avbd_scene::exact_u32(word(super::avbd_scene::ELEMENT_VERTEX_COUNT)?)
                .filter(|count| *count == ornis_gpu_avbd::element_kind_vertices(kind))
                .ok_or(crate::gpu::GpuContactSceneError::ElementVertexCount {
                    element,
                    vertex_count: scene.words[base + super::avbd_scene::ELEMENT_VERTEX_COUNT]
                        as u32,
                })?;
        let mut vertices = Vec::with_capacity(vertex_count as usize);
        for slot in 0..vertex_count as usize {
            let vertex = super::avbd_scene::exact_u32(word(super::avbd_scene::ELEMENT_V0 + slot)?)
                .ok_or(crate::gpu::GpuContactSceneError::MalformedElementRegion {
                    elements_off: scene.elements_off,
                    words: scene.words.len(),
                })?;
            vertices.push(vertex);
        }
        element_vertices.push(vertices);
    }
    let element_incidence_words = scene.words.get(records_end..).unwrap_or_default().to_vec();
    for entry in &element_incidence_words {
        let valid = super::avbd_scene::exact_u32(*entry)
            .is_some_and(|element| (element as usize) < scene.elements);
        if !valid {
            return Err(crate::gpu::GpuContactSceneError::MalformedElementRegion {
                elements_off: scene.elements_off,
                words: scene.words.len(),
            }
            .into());
        }
    }
    Ok(ElementTail {
        elements_off,
        elements,
        element_vertices,
        element_incidence: element_incidence_words.len(),
        element_incidence_words,
    })
}

/// The scene-facing metadata retained from the latest systems upload.
#[derive(Clone, Copy, Debug, Default)]
struct StagedSystem {
    pair_start: f32,
    pair_count: f32,
    joint_start: f32,
    joint_count: f32,
    /// `dof_kind` (`0` rigid, `1` particle) from the system record.
    dof_kind: f32,
    /// Scalar rows of a rigid body or element CSR start of a particle.
    row_start: f32,
    /// Scalar rows of a rigid body or element CSR count of a particle.
    row_count: f32,
}

enum MultiSweepMode<'a> {
    Direct(&'a crate::gpu::GpuContactScene),
    Staged(GpuAvbdSceneId),
    StagedWithDual(GpuAvbdSceneId),
}

impl MultiSweepMode<'_> {
    fn stage(
        self,
        solver: &WgpuAvbdMultiSolver,
    ) -> Result<(GpuAvbdSceneId, Option<SceneMetadata>), GpuDispatchError> {
        match self {
            Self::Direct(scene) => Ok((solver.upload_scene(scene)?, None)),
            Self::Staged(scene_id) => Ok((scene_id, None)),
            Self::StagedWithDual(scene_id) => {
                Ok((scene_id, Some(solver.prepare_contact_dual(scene_id)?)))
            }
        }
    }
}

#[derive(Default)]
struct MultiSweepReadback {
    deltas: Vec<GpuBodyState>,
    oks: Vec<f32>,
    dual_scene: Option<crate::gpu::GpuContactScene>,
}

/// One coherent owner for systems and scene staging metadata.
#[derive(Default)]
struct StagedState {
    /// Staged systems grouped per colour slot; single-colour uploads store one
    /// group. Every group is validated against the scene once per sweep.
    systems: Vec<Vec<StagedSystem>>,
    scene_pairs_staged: bool,
    scene: Option<StagedScene>,
    next_generation: u64,
}

static NEXT_SCENE_OWNER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Initial number of per-colour staging slots.
///
/// Slots grow on demand up to [`MAX_COLOR_SLOTS`], so a one- or three-colour
/// scene pays for the colours it stages instead of reserving the worst case
/// (64x) up front.
const INITIAL_COLOR_SLOTS: usize = 1;

/// Per-colour staging buffers, grown on demand by [`ColorSlots::ensure`].
///
/// One slot holds the systems and rows of one colour plus that colour's
/// `ok`-flag readback. Every bind group that references these buffers lives
/// here too: growth recreates the buffers, so cached bind groups from the
/// previous generation must be dropped with them.
struct ColorSlots {
    /// Number of colour slots `sys_buf`, `row_buf`, `index_buf` and `readback_ok` hold.
    capacity: usize,
    sys_buf: wgpu::Buffer,
    row_buf: wgpu::Buffer,
    /// Per-colour vertex index lists: one `u32` word per roster slot plus the
    /// length header (#350 M4 compaction).
    index_buf: wgpu::Buffer,
    readback_ok: wgpu::Buffer,
    /// One lazily built bind group per slot; created on first use and kept for
    /// the lifetime of the buffers.
    bind_groups: Vec<std::sync::OnceLock<wgpu::BindGroup>>,
    /// Dual-kernel bind group: reads the slot-0 systems by body index.
    scene_dual_bind_group: std::sync::OnceLock<wgpu::BindGroup>,
}

/// Storage-buffer bind-group layout entry for the multi kernel.
fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// Uniform-buffer bind-group layout entry for the multi kernel.
fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// Bytes per colour slot of the vertex index-list buffer: the length header
/// plus one word per roster slot, padded to the binding-offset alignment.
fn index_slot_stride(max_bodies: usize, alignment: u64) -> u64 {
    ((max_bodies as u64 + 1) * F32_BYTES)
        .div_ceil(alignment)
        .max(1)
        * alignment
}

fn slot_bytes(
    per_slot: u64,
    slots: usize,
    limit: u64,
    resource: &'static str,
) -> Result<u64, GpuDispatchError> {
    match per_slot.checked_mul(slots as u64) {
        Some(needed) if needed <= limit => Ok(needed),
        overflow => Err(GpuDispatchError::CapacityExceeded {
            resource,
            needed: overflow.unwrap_or(u64::MAX),
            capacity: limit,
        }),
    }
}

/// Typed capacity error for a byte-sized buffer measurement.
fn capacity_bytes(resource: &'static str, needed: u64, capacity: u64) -> GpuDispatchError {
    GpuDispatchError::CapacityExceeded {
        resource,
        needed,
        capacity,
    }
}

/// Per-slot bytes of a `count`-element slot buffer, checked against the
/// storage-buffer binding limit.
fn checked_slot_stride(
    count: usize,
    stride: u64,
    binding_limit: u64,
    resource: &'static str,
) -> Result<u64, GpuDispatchError> {
    match (count as u64).checked_mul(stride) {
        Some(bytes) if bytes <= binding_limit => Ok(bytes),
        overflow => Err(capacity_bytes(
            resource,
            overflow.unwrap_or(u64::MAX),
            binding_limit,
        )),
    }
}

/// Per-slot colour buffer sizes for the given caps, validated against the
/// storage-buffer binding limit and the slot-offset alignment.
///
/// Every per-slot stride is also used as a binding-offset multiplier
/// (`slot * stride`), so `systems` and `rows` must be multiples of
/// `alignment` (the device's `min_storage_buffer_offset_alignment`); a
/// non-multiple is [`GpuDispatchError::SlotAlignment`] rather than an invalid
/// bind group for slot >= 1. The index list is padded to the alignment by
/// [`index_slot_stride`]. Pure so tests can exercise alignments the local
/// adapter does not report.
fn color_slot_sizes(
    max_bodies: usize,
    max_rows: usize,
    binding_limit: u64,
    alignment: u64,
) -> Result<SlotSizes, GpuDispatchError> {
    let systems = checked_slot_stride(
        max_bodies,
        GPU_AVBD_MULTI_SYSTEM_STRIDE,
        binding_limit,
        "systems binding size",
    )?;
    let rows = checked_slot_stride(
        max_rows,
        GPU_AVBD_ROW_STRIDE,
        binding_limit,
        "rows binding size",
    )?;
    let oks = (max_bodies as u64)
        .checked_mul(F32_BYTES)
        .ok_or_else(|| capacity_bytes("colour ok flags", u64::MAX, binding_limit))?;
    // Index list: a length header plus one word per roster slot, padded so
    // the next slot's binding offset stays aligned.
    let indices = index_slot_stride(max_bodies, alignment);
    if indices > binding_limit {
        return Err(capacity_bytes(
            "indices binding size",
            indices,
            binding_limit,
        ));
    }
    for (slot, stride) in [("systems", systems), ("rows", rows)] {
        if !stride.is_multiple_of(alignment) {
            return Err(GpuDispatchError::SlotAlignment {
                slot,
                stride,
                alignment,
            });
        }
    }
    Ok(SlotSizes {
        systems,
        rows,
        indices,
        oks,
    })
}

/// Bytes per colour slot of the four per-slot buffers.
#[derive(Clone, Copy)]
struct SlotSizes {
    /// Systems record bytes.
    systems: u64,
    /// Scalar row bytes.
    rows: u64,
    /// Vertex index-list bytes.
    indices: u64,
    /// `ok`-flag readback bytes.
    oks: u64,
}

impl ColorSlots {
    fn new(
        device: &wgpu::Device,
        max_bodies: usize,
        max_rows: usize,
        capacity: usize,
    ) -> Result<Self, GpuDispatchError> {
        let (sizes, buffer_limit) = Self::slot_plan(device, max_bodies, max_rows)?;
        let (sys_buf, row_buf, index_buf, readback_ok) =
            Self::allocate_buffers(device, sizes, capacity, buffer_limit)?;
        Ok(Self {
            capacity,
            sys_buf,
            row_buf,
            index_buf,
            readback_ok,
            bind_groups: (0..capacity).map(|_| std::sync::OnceLock::new()).collect(),
            scene_dual_bind_group: std::sync::OnceLock::new(),
        })
    }

    /// Per-slot buffer sizes and the device buffer limit, validated against the
    /// binding limit and the slot-offset alignment.
    fn slot_plan(
        device: &wgpu::Device,
        max_bodies: usize,
        max_rows: usize,
    ) -> Result<(SlotSizes, u64), GpuDispatchError> {
        let limits = device.limits();
        let sizes = color_slot_sizes(
            max_bodies,
            max_rows,
            limits.max_storage_buffer_binding_size,
            limits.min_storage_buffer_offset_alignment as u64,
        )?;
        Ok((sizes, limits.max_buffer_size))
    }

    /// Allocate one slot generation's systems, rows, index-list and
    /// `ok`-readback buffers.
    fn allocate_buffers(
        device: &wgpu::Device,
        sizes: SlotSizes,
        capacity: usize,
        buffer_limit: u64,
    ) -> Result<(wgpu::Buffer, wgpu::Buffer, wgpu::Buffer, wgpu::Buffer), GpuDispatchError> {
        let allocate = |label: &str, size: u64, usage: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let storage_usage = wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST;
        Ok((
            allocate(
                "physics_avbd_multi_systems",
                slot_bytes(sizes.systems, capacity, buffer_limit, "colour systems")?,
                storage_usage,
            ),
            allocate(
                "physics_avbd_multi_rows",
                slot_bytes(sizes.rows, capacity, buffer_limit, "colour rows")?,
                storage_usage,
            ),
            allocate(
                "physics_avbd_multi_indices",
                slot_bytes(sizes.indices, capacity, buffer_limit, "colour indices")?,
                storage_usage,
            ),
            allocate(
                "physics_avbd_multi_ok_readback",
                slot_bytes(sizes.oks, capacity, buffer_limit, "colour ok flags")?,
                wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            ),
        ))
    }

    /// Grow to at least `needed` slots, bounded by [`MAX_COLOR_SLOTS`].
    ///
    /// Sizes are checked against `max_buffer_size` before allocation, so an
    /// oversized request is a typed [`GpuDispatchError::CapacityExceeded`]
    /// instead of a wgpu validation panic.
    // qual:allow(iosp) reason: "one grow-or-keep decision; buffer validation and creation stay in the constructor it delegates to"
    fn ensure(
        &mut self,
        device: &wgpu::Device,
        max_bodies: usize,
        max_rows: usize,
        needed: usize,
    ) -> Result<(), GpuDispatchError> {
        if needed <= self.capacity {
            return Ok(());
        }
        debug_assert!(needed <= MAX_COLOR_SLOTS);
        let capacity = needed.next_power_of_two().min(MAX_COLOR_SLOTS);
        *self = Self::new(device, max_bodies, max_rows, capacity)?;
        Ok(())
    }
}

// Slot buffers are WGSL storage arrays: 16-byte-aligned records keep every
// element aligned, and the minimum capacity already satisfies the 256-byte
// binding-offset alignment most devices report.
const _: () = {
    assert!(GPU_AVBD_MULTI_SYSTEM_STRIDE.is_multiple_of(16));
    assert!(GPU_AVBD_ROW_STRIDE.is_multiple_of(16));
    assert!((MIN_BUFFER_CAP as u64 * GPU_AVBD_MULTI_SYSTEM_STRIDE).is_multiple_of(256));
    assert!((MIN_BUFFER_CAP as u64 * GPU_AVBD_ROW_STRIDE).is_multiple_of(256));
};

/// Multi-row GPU AVBD solver: dispatches `cs_main_multi` over staged
/// [`GpuAvbdMultiSystem`] records and a packed contact/joint scene whose rows
/// are rebuilt from live device poses. Compatibility scenes without packed
/// joints can still supply host-stamped rows.
///
/// Discovery and graph coloring remain on the host. All primal colours plus
/// contact and supported joint dual-updates for every solver
/// iteration share one submission and one final pose readback per step, so
/// poses and dual state never round-trip through the host inside the loop.
/// Use [`avbd_stage_multi_solve`] as the host-row CPU reference and the
/// engine-level parity tests for the device-scene path.
///
/// # Concurrency
/// The solver is not reentrant: the full sequence from any upload through
/// dispatch and readback must be externally serialised. This also applies to
/// engine clones sharing one `Arc<Self>`; see `_staging_note` for the ownership
/// rationale.
pub struct WgpuAvbdMultiSolver {
    device: std::sync::Arc<wgpu::Device>,
    queue: std::sync::Arc<wgpu::Queue>,
    pipeline: wgpu::ComputePipeline,
    scene_dual_pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    scene_dual_layout: wgpu::BindGroupLayout,
    /// Owning staging state: the sweep writes `sys_buf`/`row_buf` and maps the
    /// readback buffers through `&self`, so two *concurrent* sweeps on one
    /// solver would overwrite each other's staging and re-map a live readback.
    ///
    /// The solver therefore lives behind an `Arc` (one device, shared by engine
    /// clones) but must be driven by one thread at a time. `PhysicsEngine`
    /// requires `Send + Sync`, so the type cannot express "not shareable" —
    /// the guarantee is the `&mut self` on `AvbdEngine::step`: reaching the
    /// solver requires exclusive borrow of the engine that owns the `Arc`.
    /// Clones share the device and the buffers, so stepping two clones from two
    /// threads is the caller's contract violation, not something this type
    /// prevents. A per-clone staging pool is the fix if that ever becomes a
    /// real usage; it is not worth the per-sweep cost today.
    _staging_note: std::marker::PhantomData<()>,
    /// Per-colour staging buffers, grown on demand to the colour count in use.
    color_slots: std::sync::Mutex<ColorSlots>,
    /// Per-slot systems binding size (`max_bodies × stride`); non-zero because
    /// both caps are normalised to at least `MIN_BUFFER_CAP`.
    systems_binding: std::num::NonZeroU64,
    /// Per-slot rows binding size (`max_rows × stride`).
    rows_binding: std::num::NonZeroU64,
    delta_buf: wgpu::Buffer,
    ok_buf: wgpu::Buffer,
    pose_buf: wgpu::Buffer,
    scene_buf: wgpu::Buffer,
    /// Bytes reserved in `scene_buf`.
    scene_cap: u64,
    /// Process-local identity embedded in scene tokens.
    scene_owner: u64,
    /// Coherent systems/scene metadata for the buffers currently staged.
    staged_state: std::sync::Mutex<StagedState>,
    count_buf: wgpu::Buffer,
    dt_buf: wgpu::Buffer,
    readback_delta: wgpu::Buffer,
    readback_poses: wgpu::Buffer,
    readback_scene: wgpu::Buffer,
    /// Number of pose buffer copy-to-readback operations, for loop diagnostics.
    #[cfg(test)]
    pose_readback_copies: std::sync::atomic::AtomicU64,
    /// Number of scene uploads that reused the immutable pair prefix.
    #[cfg(test)]
    scene_prefix_reuses: std::sync::atomic::AtomicU64,
    /// Unit-test fault injection after the fused submission has completed.
    #[cfg(test)]
    fail_after_submit: std::sync::atomic::AtomicBool,
    /// Maximum bodies one dispatch covers.
    pub max_bodies: usize,
    /// Maximum scalar rows across all bodies one dispatch covers.
    pub max_rows: usize,
}

impl std::fmt::Debug for WgpuAvbdMultiSolver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WgpuAvbdMultiSolver")
            .field("max_bodies", &self.max_bodies)
            .field("max_rows", &self.max_rows)
            .finish_non_exhaustive()
    }
}

fn capacity_error(resource: &'static str, needed: usize, capacity: usize) -> GpuDispatchError {
    GpuDispatchError::CapacityExceeded {
        resource,
        needed: needed as u64,
        capacity: capacity as u64,
    }
}

fn checked_pow2(value: usize, resource: &'static str) -> Result<usize, GpuDispatchError> {
    value
        .checked_next_power_of_two()
        .ok_or(GpuDispatchError::CapacityExceeded {
            resource,
            needed: value as u64,
            capacity: usize::MAX as u64,
        })
}

/// Workgroups along X for one primal multi dispatch.
fn multi_workgroups(count: u32, limit: u32) -> Result<u32, GpuDispatchError> {
    let required = count.div_ceil(ornis_gpu_avbd::MULTI_WORKGROUP);
    if required > limit {
        return Err(GpuDispatchError::WorkgroupLimit {
            required,
            actual: limit,
        });
    }
    Ok(required)
}

fn compile_avbd_shader<'a>(
    device: &wgpu::Device,
    label: &str,
    source: impl Into<std::borrow::Cow<'a, str>>,
) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

fn scene_bytes(words: usize, buffer_limit: u64) -> Result<u64, GpuDispatchError> {
    (words as u64)
        .checked_mul(F32_BYTES)
        .ok_or(GpuDispatchError::CapacityExceeded {
            resource: "scene buffer bytes",
            needed: u64::MAX,
            capacity: buffer_limit,
        })
}

fn scene_buffer_cap(scene_words: usize, buffer_limit: u64) -> Result<u64, GpuDispatchError> {
    let requested = scene_bytes(scene_words.max(MIN_BUFFER_CAP), buffer_limit)?;
    if requested > buffer_limit {
        return Err(GpuDispatchError::CapacityExceeded {
            resource: "scene buffer bytes",
            needed: requested,
            capacity: buffer_limit,
        });
    }
    let rounded = scene_bytes(
        checked_pow2(scene_words, "scene_words")?.max(MIN_BUFFER_CAP),
        buffer_limit,
    )?;
    Ok(rounded.min(buffer_limit))
}

fn validate_staged_systems(
    systems: &[StagedSystem],
    scene: &StagedScene,
) -> Result<(), GpuDispatchError> {
    for (pair, &(a, b)) in scene.endpoints.iter().enumerate() {
        if a as usize >= systems.len() || b as usize >= systems.len() {
            return Err(crate::gpu::GpuContactSceneError::BodyIndexOutOfBounds {
                pair,
                a,
                b,
                bodies: systems.len(),
            }
            .into());
        }
    }
    for (joint, segments) in scene.joint_endpoints.iter().enumerate() {
        for &(a, b) in segments {
            if a as usize >= systems.len() || b as usize >= systems.len() {
                return Err(
                    crate::gpu::GpuContactSceneError::JointBodyIndexOutOfBounds {
                        joint,
                        a,
                        b,
                        bodies: systems.len(),
                    }
                    .into(),
                );
            }
        }
    }
    for (element, vertices) in scene.element_vertices.iter().enumerate() {
        for &vertex in vertices {
            if vertex as usize >= systems.len() {
                return Err(crate::gpu::GpuContactSceneError::ElementVertex {
                    element,
                    vertex,
                    bodies: systems.len(),
                }
                .into());
            }
        }
    }
    for (body, system) in systems.iter().enumerate() {
        validate_staged_system(body, system, scene)?;
    }
    Ok(())
}

/// Validate one staged system against the scene: `dof_kind`, M0 row support,
/// then its pair and joint CSR ranges.
fn validate_staged_system(
    body: usize,
    system: &StagedSystem,
    scene: &StagedScene,
) -> Result<(), GpuDispatchError> {
    validate_dof_kind(body, system)?;
    validate_pair_range(body, system, scene)?;
    validate_joint_range(body, system, scene)?;
    validate_element_range(body, system, scene)
}

/// Validate the `dof_kind` tag and the rows ported for a particle.
fn validate_dof_kind(body: usize, system: &StagedSystem) -> Result<(), GpuDispatchError> {
    let dof_kind = system.dof_kind;
    if dof_kind != ornis_gpu_avbd::DOF_KIND_RIGID as f32
        && dof_kind != ornis_gpu_avbd::DOF_KIND_PARTICLE as f32
    {
        return Err(GpuDispatchError::UnknownDofKind {
            body,
            kind: dof_kind,
        });
    }
    if dof_kind == ornis_gpu_avbd::DOF_KIND_PARTICLE as f32 {
        // A particle's `row_start`/`row_count` are its element CSR range
        // (#350), never host rows; joint rows on a particle (attachments) are
        // not ported yet, and silently dropping them would diverge from the
        // CPU sweep.
        let (row, value) = ("joint_count", system.joint_count);
        if value != 0.0 {
            return Err(GpuDispatchError::UnsupportedParticleRow { body, row, value });
        }
    }
    Ok(())
}

/// Validate one particle's CSR element range against the element incidence
/// list. Rigid bodies keep host-row semantics in those words.
fn validate_element_range(
    body: usize,
    system: &StagedSystem,
    scene: &StagedScene,
) -> Result<(), GpuDispatchError> {
    if system.dof_kind != ornis_gpu_avbd::DOF_KIND_PARTICLE as f32 {
        return Ok(());
    }
    element_range_check(
        body,
        system.row_start,
        system.row_count,
        &ElementIncidence {
            vertices: &scene.element_vertices,
            words: &scene.element_incidence_words,
            len: scene.element_incidence,
            elements_off: scene.elements_off as usize,
        },
    )
    .map_err(Into::into)
}

/// Packed vertex→element incidence list as the range check reads it.
struct ElementIncidence<'a> {
    /// Vertex indices of every element record.
    vertices: &'a [Vec<u32>],
    /// CSR entries (element indices).
    words: &'a [f32],
    /// Number of valid entries in `words`.
    len: usize,
    /// Element-region offset, for the malformed-entry error.
    elements_off: usize,
}

/// Core of the element CSR range check, pure so every error variant has a
/// direct test.
fn element_range_check(
    body: usize,
    row_start: f32,
    row_count: f32,
    incidence: &ElementIncidence<'_>,
) -> Result<(), crate::gpu::GpuContactSceneError> {
    use crate::gpu::GpuContactSceneError;
    let (Some(start), Some(count)) = (
        super::avbd_scene::exact_u32(row_start),
        super::avbd_scene::exact_u32(row_count),
    ) else {
        return Err(GpuContactSceneError::ElementRangeNotExact { body });
    };
    let end = (start as usize)
        .checked_add(count as usize)
        .filter(|end| *end <= incidence.len);
    let Some(end) = end else {
        return Err(GpuContactSceneError::ElementRangeOutOfBounds {
            body,
            start,
            count,
            incidence: incidence.len,
        });
    };
    for entry in start as usize..end {
        let element = incidence
            .words
            .get(entry)
            .copied()
            .and_then(super::avbd_scene::exact_u32)
            .filter(|element| (*element as usize) < incidence.vertices.len());
        let Some(element) = element else {
            return Err(GpuContactSceneError::MalformedElementRegion {
                elements_off: incidence.elements_off,
                words: incidence.len,
            });
        };
        if !incidence.vertices[element as usize].contains(&(body as u32)) {
            return Err(GpuContactSceneError::ElementVertexMismatch { body, element });
        }
    }
    Ok(())
}

/// Validate one body's CSR pair range against the pair incidence list.
fn validate_pair_range(
    body: usize,
    system: &StagedSystem,
    scene: &StagedScene,
) -> Result<(), GpuDispatchError> {
    let (Some(start), Some(count)) = (
        super::avbd_scene::exact_u32(system.pair_start),
        super::avbd_scene::exact_u32(system.pair_count),
    ) else {
        return Err(crate::gpu::GpuContactSceneError::PairRangeNotExact { body }.into());
    };
    let end = (start as usize)
        .checked_add(count as usize)
        .filter(|end| *end <= scene.id.pairs);
    let Some(end) = end else {
        return Err(crate::gpu::GpuContactSceneError::PairRangeOutOfBounds {
            body,
            start,
            count,
            pairs: scene.id.pairs,
        }
        .into());
    };
    for pair in start as usize..end {
        let (a, b) = scene.endpoints[pair];
        if pair_names_body(pair, body, scene) {
            continue;
        }
        return Err(crate::gpu::GpuContactSceneError::PairBodyMismatch { body, pair, a, b }.into());
    }
    Ok(())
}

/// Whether packed pair `pair` names `body`: either endpoint word or any entry
/// of its weighted side list (#350 M4).
fn pair_names_body(pair: usize, body: usize, scene: &StagedScene) -> bool {
    let (a, b) = scene.endpoints[pair];
    if a as usize == body || b as usize == body {
        return true;
    }
    let pair_base = pair * crate::gpu::PAIR_WORDS;
    for (start_offset, count_offset) in [
        (
            ornis_gpu_avbd::SCENE_PAIR_SIDE_A as usize,
            ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize,
        ),
        (
            ornis_gpu_avbd::SCENE_PAIR_SIDE_B as usize,
            ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize,
        ),
    ] {
        let Some(&count) = scene.pair_words.get(pair_base + count_offset) else {
            continue;
        };
        let count = count as u32 as usize;
        let side_start = scene.pair_words[pair_base + start_offset] as u32 as usize;
        for entry in 0..count {
            let word = (side_start + entry) * ornis_gpu_avbd::SCENE_SIDE_WORDS as usize;
            if scene
                .side_words
                .get(word)
                .is_some_and(|vertex| *vertex as u32 as usize == body)
            {
                return true;
            }
        }
    }
    false
}

/// Validate one body's CSR joint range against the joint incidence list.
///
/// Ranges index the list appended after the joint records; each entry must
/// name a joint whose endpoints include `body`.
fn validate_joint_range(
    body: usize,
    system: &StagedSystem,
    scene: &StagedScene,
) -> Result<(), GpuDispatchError> {
    let (Some(joint_start), Some(joint_count)) = (
        super::avbd_scene::exact_u32(system.joint_start),
        super::avbd_scene::exact_u32(system.joint_count),
    ) else {
        return Err(crate::gpu::GpuContactSceneError::JointRangeNotExact { body }.into());
    };
    let joint_end = (joint_start as usize)
        .checked_add(joint_count as usize)
        .filter(|end| *end <= scene.joint_incidence);
    let Some(joint_end) = joint_end else {
        return Err(crate::gpu::GpuContactSceneError::JointRangeOutOfBounds {
            body,
            start: joint_start,
            count: joint_count,
            incidence: scene.joint_incidence,
        }
        .into());
    };
    for entry in joint_start as usize..joint_end {
        let joint = scene
            .joint_incidence_words
            .get(entry)
            .copied()
            .and_then(super::avbd_scene::exact_u32)
            .filter(|joint| (*joint as usize) < scene.joint_endpoints.len());
        let Some(joint) = joint else {
            return Err(crate::gpu::GpuContactSceneError::MalformedJoint { joint: entry }.into());
        };
        let segments = &scene.joint_endpoints[joint as usize];
        let owns = segments
            .iter()
            .any(|&(a, b)| a as usize == body || b as usize == body);
        if !owns {
            let (a, b) = segments
                .first()
                .copied()
                .unwrap_or((body as u32, body as u32));
            return Err(
                crate::gpu::GpuContactSceneError::JointBodyMismatch { body, joint, a, b }.into(),
            );
        }
    }
    Ok(())
}

impl WgpuAvbdMultiSolver {
    /// Create a host-rows-only multi-row solver with no packed-scene capacity.
    ///
    /// Use [`Self::new_with_scene_capacity`] when contact rows are rebuilt from
    /// a packed device scene. This constructor intentionally has no heuristic
    /// for pair/point storage.
    ///
    /// The multi-row kernel binds six storage buffers in one shader stage
    /// ([`MULTI_REQUIRED_STORAGE_BUFFERS`]). `WgpuContext::new()` requests
    /// wgpu's downlevel defaults (four), so a caller wiring this solver must
    /// raise `max_storage_buffers_per_shader_stage` when creating the device
    /// (the runner and shell request 8; `WgpuContext::try_new_with_limits`
    /// accepts explicit limits). A too-low limit is the typed
    /// [`GpuDispatchError::StorageBufferLimit`], never a silent degrade.
    ///
    /// # Errors
    /// Returns [`GpuDispatchError::StorageBufferLimit`] when the device cannot
    /// bind all six storage buffers used by the multi-row kernel.
    pub fn new(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        max_bodies: usize,
        max_rows: usize,
    ) -> Result<Self, GpuDispatchError> {
        Self::new_with_scene_capacity(device, queue, max_bodies, max_rows, 0)
    }

    /// Create a solver with an explicit packed-scene word capacity.
    ///
    /// Use this when contact rows live in a scene buffer rather than in `rows`:
    /// joint-row count alone is not a valid estimate for pair/point storage.
    ///
    /// Requires a device with at least [`MULTI_REQUIRED_STORAGE_BUFFERS`]
    /// storage buffers per shader stage; `WgpuContext::new()`'s downlevel
    /// defaults are lower, so raise the limit at device creation (see
    /// [`Self::new`]).
    ///
    /// # Errors
    /// Returns [`GpuDispatchError::StorageBufferLimit`] when the device cannot
    /// bind all seven storage buffers used by the multi-row kernel, and
    /// [`GpuDispatchError::SlotAlignment`] when a colour-slot stride is not a
    /// multiple of the device's storage-buffer offset alignment.
    // qual:allow(iosp) reason: "device-scene constructor: limit check, shader/layout setup and buffer allocation are the stages of one setup"
    pub fn new_with_scene_capacity(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        max_bodies: usize,
        max_rows: usize,
        scene_words: usize,
    ) -> Result<Self, GpuDispatchError> {
        let actual = device.limits().max_storage_buffers_per_shader_stage;
        if actual < MULTI_REQUIRED_STORAGE_BUFFERS {
            return Err(GpuDispatchError::StorageBufferLimit {
                required: MULTI_REQUIRED_STORAGE_BUFFERS,
                actual,
            });
        }
        let buffer_limit = device
            .limits()
            .max_buffer_size
            .min(device.limits().max_storage_buffer_binding_size);
        // Check the requested bytes before rounding. A scene that fits the
        // device must not become invalid merely because its power-of-two
        // allocation would cross the limit; clamp only that spare rounding.
        let scene_cap = scene_buffer_cap(scene_words, buffer_limit)?;
        let source = avbd_multi_wgsl();
        let shader = compile_avbd_shader(&device, "physics_avbd_multi", source);
        let bind_group_entries = [
            storage_entry(0, true),
            storage_entry(1, true),
            storage_entry(2, false),
            storage_entry(MULTI_BINDING_OK, false),
            storage_entry(MULTI_BINDING_POSES, false),
            storage_entry(MULTI_BINDING_SCENE, true),
            uniform_entry(MULTI_BINDING_COUNT),
            uniform_entry(MULTI_BINDING_DT),
            storage_entry(MULTI_BINDING_INDICES, true),
        ];
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("physics_avbd_multi_bgl"),
            entries: &bind_group_entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("physics_avbd_multi_layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let mut scene_dual_entries = bind_group_entries;
        scene_dual_entries[4] = storage_entry(MULTI_BINDING_POSES, true);
        scene_dual_entries[5] = storage_entry(MULTI_BINDING_SCENE, false);
        let scene_dual_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("physics_avbd_scene_dual_bgl"),
            entries: &scene_dual_entries,
        });
        let scene_dual_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("physics_avbd_scene_dual_layout"),
                bind_group_layouts: &[Some(&scene_dual_layout)],
                immediate_size: 0,
            });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("physics_avbd_multi_pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(AVBD_MULTI_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        let dual_shader =
            compile_avbd_shader(&device, "physics_avbd_scene_dual", avbd_scene_dual_wgsl());
        let scene_dual_pipeline =
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("physics_avbd_scene_dual_pipeline"),
                layout: Some(&scene_dual_pipeline_layout),
                module: &dual_shader,
                entry_point: Some(AVBD_SCENE_DUAL_ENTRY),
                compilation_options: Default::default(),
                cache: None,
            });
        // Normalise the caps ONCE, and store the normalised values: `upload`,
        // `solve` and `can_stage` must all compare against the same number, or
        // a caller passing `max_bodies = 8` for a 9-body scene passes the
        // capacity check and then panics in `upload`.
        let max_bodies = checked_pow2(max_bodies, "max_bodies")?.max(MIN_BUFFER_CAP);
        let max_rows = checked_pow2(max_rows, "max_rows")?.max(MIN_BUFFER_CAP);
        let cap = max_bodies as u64;
        let systems_binding = std::num::NonZeroU64::new(
            max_bodies as u64 * GPU_AVBD_MULTI_SYSTEM_STRIDE,
        )
        .ok_or(GpuDispatchError::CapacityExceeded {
            resource: "systems binding size",
            needed: 1,
            capacity: 0,
        })?;
        let rows_binding = std::num::NonZeroU64::new(max_rows as u64 * GPU_AVBD_ROW_STRIDE).ok_or(
            GpuDispatchError::CapacityExceeded {
                resource: "rows binding size",
                needed: 1,
                capacity: 0,
            },
        )?;
        let storage_buf = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let color_slots = ColorSlots::new(&device, max_bodies, max_rows, INITIAL_COLOR_SLOTS)?;
        let delta_buf = storage_buf("physics_avbd_multi_delta", cap * super::GPU_BODY_STRIDE);
        let ok_buf = storage_buf("physics_avbd_multi_ok", cap * F32_BYTES);
        // The kernel integrates into the pose buffer, so it needs COPY_SRC for
        // the once-per-step readback and COPY_DST for the staged poses.
        let pose_buf = storage_buf("physics_avbd_multi_poses", cap * GpuAvbdPose::STRIDE);
        // Contact scene: pairs then points, with capacity fixed at construction.
        let scene_buf = storage_buf("physics_avbd_multi_scene", scene_cap);
        let uniform_buf = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let dual_count_offset = device.limits().min_uniform_buffer_offset_alignment as u64;
        let count_buf = uniform_buf(
            "physics_avbd_multi_count",
            dual_count_offset + UNIFORM_BLOCK_BYTES,
        );
        let dt_buf = uniform_buf("physics_avbd_multi_dt", UNIFORM_BLOCK_BYTES);
        let readback = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let readback_delta = readback(
            "physics_avbd_multi_delta_readback",
            cap * super::GPU_BODY_STRIDE,
        );
        let readback_poses = readback(
            "physics_avbd_multi_poses_readback",
            cap * GpuAvbdPose::STRIDE,
        );
        let readback_scene = readback("physics_avbd_multi_scene_readback", scene_cap);
        Ok(Self {
            device,
            queue,
            pipeline,
            scene_dual_pipeline,
            bind_group_layout,
            scene_dual_layout,
            color_slots: std::sync::Mutex::new(color_slots),
            systems_binding,
            rows_binding,
            delta_buf,
            ok_buf,
            pose_buf,
            scene_buf,
            scene_cap,
            scene_owner: NEXT_SCENE_OWNER.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            staged_state: std::sync::Mutex::new(StagedState::default()),
            count_buf,
            dt_buf,
            readback_delta,
            readback_poses,
            readback_scene,
            #[cfg(test)]
            pose_readback_copies: std::sync::atomic::AtomicU64::new(0),
            #[cfg(test)]
            scene_prefix_reuses: std::sync::atomic::AtomicU64::new(0),
            #[cfg(test)]
            fail_after_submit: std::sync::atomic::AtomicBool::new(false),
            max_bodies,
            max_rows,
            _staging_note: std::marker::PhantomData,
        })
    }

    /// Whether dispatching touches the device. Always `true` for this solver.
    pub fn runs_on_device(&self) -> bool {
        true
    }

    /// Number of pose buffer copy-to-readback operations since construction.
    ///
    /// Diagnostic only: the fused colour loop increments this once per sweep,
    /// regardless of how many solver iterations the sweep encodes.
    #[cfg(test)]
    pub fn pose_readback_copies(&self) -> u64 {
        self.pose_readback_copies
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Number of scene uploads that reused the immutable pair prefix.
    ///
    /// Diagnostic only: an upload reuses the prefix when the newly packed pair
    /// region is bit-identical to the one already on the device.
    #[cfg(test)]
    pub fn scene_prefix_reuses(&self) -> u64 {
        self.scene_prefix_reuses
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Fail once after the fused submission, before any host pose is adopted.
    #[cfg(test)]
    pub(crate) fn fail_after_submit_once(&self) {
        self.fail_after_submit
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether `systems`/`rows` fit the buffers this solver allocated.
    ///
    /// Staged rows grow as contacts settle, so callers that re-stage every
    /// iteration must check this instead of assuming the construction size
    /// still holds.
    pub fn can_stage(&self, systems: usize, rows: usize) -> bool {
        systems <= self.max_bodies && rows <= self.max_rows
    }

    /// Whether a packed scene fits the scene buffer.
    ///
    /// Separate from [`Self::can_stage`]: the scene is packed in `f32` words
    /// and can outgrow the row buffer (a pair with several points costs more
    /// words than the rows it stamps). Writing past it would silently corrupt
    /// the next buffer, so the size is checked before every upload.
    pub fn can_stage_scene(&self, scene: &crate::gpu::GpuContactScene) -> bool {
        scene.words.len() as u64 * F32_BYTES <= self.scene_cap
    }

    /// Bind-group entries shared by the primal and dual layouts.
    ///
    /// Both kernels read `systems`/`rows` by body index (slot 0), the same
    /// poses and the same scene; only the count-uniform offset and the layout's
    /// access qualifiers differ.
    // qual:allow(dry, boilerplate) reason: "the nine-entry wgpu binding table is the GPU ABI; one helper keeps primal and dual layouts from drifting apart"
    fn colour_bind_group_entries<'a>(
        &'a self,
        slots: &'a ColorSlots,
        slot: usize,
        count_offset: u64,
    ) -> [wgpu::BindGroupEntry<'a>; 9] {
        [
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &slots.sys_buf,
                    offset: slot as u64 * self.max_bodies as u64 * GPU_AVBD_MULTI_SYSTEM_STRIDE,
                    size: Some(self.systems_binding),
                }),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &slots.row_buf,
                    offset: slot as u64 * self.max_rows as u64 * GPU_AVBD_ROW_STRIDE,
                    size: Some(self.rows_binding),
                }),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: self.delta_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: MULTI_BINDING_OK,
                resource: self.ok_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: MULTI_BINDING_COUNT,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &self.count_buf,
                    offset: count_offset,
                    size: std::num::NonZeroU64::new(UNIFORM_BLOCK_BYTES),
                }),
            },
            wgpu::BindGroupEntry {
                binding: MULTI_BINDING_POSES,
                resource: self.pose_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: MULTI_BINDING_SCENE,
                resource: self.scene_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: MULTI_BINDING_DT,
                resource: self.dt_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: MULTI_BINDING_INDICES,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &slots.index_buf,
                    offset: slot as u64
                        * index_slot_stride(
                            self.max_bodies,
                            self.device.limits().min_storage_buffer_offset_alignment as u64,
                        ),
                    size: std::num::NonZeroU64::new((self.max_bodies as u64 + 1) * F32_BYTES),
                }),
            },
        ]
    }

    /// Per-slot primal bind group, created once and cached for the buffer
    /// generation. `slots` must hold `slot` (guaranteed by `ensure`).
    fn color_bind_group<'a>(&self, slots: &'a ColorSlots, slot: usize) -> &'a wgpu::BindGroup {
        slots.bind_groups[slot].get_or_init(|| {
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("physics_avbd_multi_colour_bg"),
                layout: &self.bind_group_layout,
                entries: &self.colour_bind_group_entries(slots, slot, 0),
            })
        })
    }

    /// Dual-kernel bind group, cached with the slot buffers it references.
    ///
    /// The dual kernel reads `systems` by body index (mass only, identical in
    /// every colour slot), so slot 0's range is bound. The group lives in
    /// [`ColorSlots`] so growing the slots cannot leave a stale binding behind.
    fn scene_dual_bind_group<'a>(&self, slots: &'a ColorSlots) -> &'a wgpu::BindGroup {
        slots.scene_dual_bind_group.get_or_init(|| {
            let count_offset = self.device.limits().min_uniform_buffer_offset_alignment as u64;
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("physics_avbd_scene_dual_bg"),
                layout: &self.scene_dual_layout,
                entries: &self.colour_bind_group_entries(slots, 0, count_offset),
            })
        })
    }

    fn check_staging(
        &self,
        systems: &[GpuAvbdMultiSystem],
        rows: &[GpuAvbdRow],
    ) -> Result<(), GpuDispatchError> {
        if systems.len() > self.max_bodies {
            return Err(capacity_error("systems", systems.len(), self.max_bodies));
        }
        if rows.len() > self.max_rows {
            return Err(capacity_error("rows", rows.len(), self.max_rows));
        }
        let scene_pairs_staged = systems.iter().any(|system| system.pair_count != 0.0);
        if scene_pairs_staged && systems.iter().any(|system| system.flags[1] != 1.0) {
            return Err(GpuDispatchError::StateKindMismatch);
        }
        Ok(())
    }

    fn system_metadata(systems: &[GpuAvbdMultiSystem]) -> Vec<StagedSystem> {
        systems
            .iter()
            .map(|system| StagedSystem {
                pair_start: system.pair_start,
                pair_count: system.pair_count,
                joint_start: system.joint_start,
                joint_count: system.joint_count,
                dof_kind: system.pad[0],
                row_start: system.row_start,
                row_count: system.row_count,
            })
            .collect()
    }

    fn stage_systems_metadata(
        &self,
        systems: &[GpuAvbdMultiSystem],
        rows: &[GpuAvbdRow],
    ) -> Result<(), GpuDispatchError> {
        self.check_staging(systems, rows)?;
        let metadata = Self::system_metadata(systems);
        let scene_pairs_staged = systems.iter().any(|system| system.pair_count != 0.0);
        let mut staged = self
            .staged_state
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        staged.systems = vec![metadata];
        staged.scene_pairs_staged = scene_pairs_staged;
        Ok(())
    }

    /// Upload one colour's systems, rows and vertex index list into its slot.
    ///
    /// The caller holds the [`ColorSlots`] guard and has ensured the slot
    /// exists; metadata is staged separately for the whole colour list. The
    /// index list is written as `[len, vertex...]` (`len = 0` = identity), so a
    /// colour dispatch can cover only its own vertices.
    fn write_color_systems(
        &self,
        slots: &ColorSlots,
        slot: usize,
        systems: &[GpuAvbdMultiSystem],
        rows: &[GpuAvbdRow],
        indices: &[u32],
    ) {
        self.queue.write_buffer(
            &slots.sys_buf,
            slot as u64 * self.max_bodies as u64 * GPU_AVBD_MULTI_SYSTEM_STRIDE,
            bytemuck::cast_slice(systems),
        );
        self.queue.write_buffer(
            &slots.row_buf,
            slot as u64 * self.max_rows as u64 * GPU_AVBD_ROW_STRIDE,
            bytemuck::cast_slice(rows),
        );
        let mut words = Vec::with_capacity(indices.len() + 1);
        words.push(indices.len() as f32);
        words.extend(indices.iter().map(|&index| index as f32));
        if !indices.is_empty() {
            // Pad to the dispatch width: the kernel maps every lane through the
            // list and rejects the out-of-roster sentinel, so no lane needs a
            // branch on the list length.
            let padded = indices
                .len()
                .div_ceil(ornis_gpu_avbd::MULTI_WORKGROUP as usize)
                * ornis_gpu_avbd::MULTI_WORKGROUP as usize;
            words.resize(1 + padded, INDEX_LIST_SENTINEL as f32);
        }
        self.queue.write_buffer(
            &slots.index_buf,
            slot as u64
                * index_slot_stride(
                    self.max_bodies,
                    self.device.limits().min_storage_buffer_offset_alignment as u64,
                ),
            bytemuck::cast_slice(&words),
        );
    }

    /// Upload staged systems and flattened scalar rows.
    ///
    /// Writes exactly the live prefix, not the padded capacity: the kernel is
    /// bounded by `count` and by each body's `row_start`/`row_count`, so the
    /// tail is never read. Scene-enabled systems must carry body velocities.
    ///
    /// # Errors
    /// Returns `CapacityExceeded` or `StateKindMismatch` without writing data.
    pub fn upload(
        &self,
        systems: &[GpuAvbdMultiSystem],
        rows: &[GpuAvbdRow],
    ) -> Result<(), GpuDispatchError> {
        self.stage_systems_metadata(systems, rows)?;
        let slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        self.write_color_systems(&slots, 0, systems, rows, &[]);
        Ok(())
    }

    /// Dispatch `cs_main_multi` over `count` systems with timestep `dt`.
    ///
    /// Blocks until the pass completes. Used by tests and by callers that need
    /// the deltas before returning; the engine step uses
    /// [`Self::sweep_round_trip`], which folds the readback into the same
    /// submission. This host-rows-only entry rejects device-scene pair ranges.
    ///
    /// # Errors
    /// Returns `SceneRequired` when the last upload contains device-scene pairs.
    pub fn solve(&self, count: u32, dt: f32) -> Result<(), GpuDispatchError> {
        self.ensure_host_rows_only()?;
        self.solve_with_points_off(count, 0, dt)
    }

    fn ensure_host_rows_only(&self) -> Result<(), GpuDispatchError> {
        let staged = self
            .staged_state
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        if staged.scene_pairs_staged {
            return Err(GpuDispatchError::SceneRequired);
        }
        Ok(())
    }

    /// Dispatch one sweep whose contact rows are rebuilt from `scene`.
    ///
    /// # Errors
    /// Returns an error when the packed scene cannot be staged.
    pub fn solve_scene(
        &self,
        count: u32,
        scene: &crate::gpu::GpuContactScene,
        dt: f32,
    ) -> Result<(), GpuDispatchError> {
        let scene_id = self.upload_scene(scene)?;
        let points_off = self.validate_staged_scene(scene_id)?;
        self.solve_with_points_off(count, points_off, dt)
    }

    fn solve_with_points_off(
        &self,
        count: u32,
        points_off: u32,
        dt: f32,
    ) -> Result<(), GpuDispatchError> {
        if count == 0 {
            return Ok(());
        }
        assert!(
            usize::try_from(count).unwrap_or(usize::MAX) <= self.max_bodies,
            "solve count {count} exceeds max_bodies {}",
            self.max_bodies
        );
        let groups = multi_workgroups(
            count,
            self.device.limits().max_compute_workgroups_per_dimension,
        )?;
        self.write_params(count, points_off, dt)?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_multi"),
            });
        self.encode_dispatch(&mut encoder, groups)?;
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        Ok(())
    }

    /// Upload every body's live pose into the pose buffer in one write.
    ///
    /// The pose records are contiguous in the buffer, so the roster is packed
    /// once and written as one range. One `write_buffer` per body made a
    /// 33-body scene pay 33 separately staged small copies per step for the
    /// same bytes.
    pub fn upload_poses(&self, poses: &[GpuAvbdPose]) {
        if poses.is_empty() {
            return;
        }
        let lanes = POSE_LANES as usize;
        let mut words = vec![0.0f32; poses.len() * lanes];
        for (index, pose) in poses.iter().enumerate() {
            let base = index * lanes;
            words[base] = pose.position[0];
            words[base + 1] = pose.position[1];
            words[base + 2] = pose.position[2];
            words[base + 4] = pose.orientation[0];
            words[base + 5] = pose.orientation[1];
            words[base + 6] = pose.orientation[2];
            words[base + 7] = pose.orientation[3];
        }
        self.queue
            .write_buffer(&self.pose_buf, 0, bytemuck::cast_slice(&words));
    }

    /// Read back the poses the kernel integrated for the first `count` bodies.
    ///
    /// # Errors
    /// [`GpuDispatchError`] when the readback cannot be mapped.
    pub fn read_poses(&self, count: usize) -> Result<Vec<GpuAvbdPose>, GpuDispatchError> {
        if count == 0 {
            return Ok(Vec::new());
        }
        let span = count as u64 * GpuAvbdPose::STRIDE;
        let slice = self.readback_poses.slice(0..span);
        super::await_map(&self.device, &slice)?;
        let out = match slice.get_mapped_range() {
            Ok(view) => {
                let words: &[f32] = bytemuck::cast_slice(&view);
                let mut acc = Vec::with_capacity(count);
                for body in 0..count {
                    let base = body * POSE_LANES as usize;
                    acc.push(GpuAvbdPose {
                        position: [words[base], words[base + 1], words[base + 2]],
                        orientation: [
                            words[base + 4],
                            words[base + 5],
                            words[base + 6],
                            words[base + 7],
                        ],
                    });
                }
                drop(view);
                acc
            }
            Err(_) => {
                self.readback_poses.unmap();
                return Err(GpuDispatchError::CallbackLost);
            }
        };
        self.readback_poses.unmap();
        Ok(out)
    }

    fn staged_scene_metadata(
        &self,
        scene_id: GpuAvbdSceneId,
    ) -> Result<SceneMetadata, GpuDispatchError> {
        let staged = self
            .staged_state
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let Some(scene) = staged.scene.as_ref() else {
            return Err(GpuDispatchError::SceneRequired);
        };
        if scene.id != scene_id {
            return Err(GpuDispatchError::SceneSnapshotMismatch);
        }
        for systems in &staged.systems {
            validate_staged_systems(systems, scene)?;
        }
        Ok(SceneMetadata {
            id: scene.id,
            pairs: scene.id.pairs,
            points: scene.points,
            points_off: scene.id.points_off,
            joints: scene.joints,
            joints_off: scene.joints_off,
            elements_off: scene.elements_off,
            elements: scene.elements,
            sides_off: scene.sides_off,
            sides: scene.sides,
            words: scene.words,
        })
    }

    fn staged_pair_words(&self, scene_id: GpuAvbdSceneId) -> Result<Vec<f32>, GpuDispatchError> {
        let staged = self
            .staged_state
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let scene = staged
            .scene
            .as_ref()
            .ok_or(GpuDispatchError::SceneRequired)?;
        if scene.id != scene_id {
            return Err(GpuDispatchError::SceneSnapshotMismatch);
        }
        Ok(scene.pair_words.clone())
    }

    fn validate_staged_scene(&self, scene_id: GpuAvbdSceneId) -> Result<u32, GpuDispatchError> {
        Ok(self.staged_scene_metadata(scene_id)?.points_off)
    }

    /// Upload the packed contact scene (pairs then points) once for later sweeps.
    ///
    /// The returned token identifies this exact upload without re-hashing the
    /// scene for each colour. Scene endpoints and systems' CSR ranges are
    /// validated together when a sweep binds systems to this token.
    ///
    /// # Errors
    /// Returns [`GpuDispatchError::SceneTooLarge`] when the scene exceeds the
    /// allocated capacity or [`GpuDispatchError::SceneLayout`] for an invalid
    /// point-region offset or packed pair record.
    pub fn upload_scene(
        &self,
        scene: &crate::gpu::GpuContactScene,
    ) -> Result<GpuAvbdSceneId, GpuDispatchError> {
        if !self.can_stage_scene(scene) {
            return Err(GpuDispatchError::SceneTooLarge {
                words: scene.words.len(),
                capacity_words: usize::try_from(self.scene_cap / F32_BYTES).unwrap_or(usize::MAX),
            });
        }
        let mut staged = self
            .staged_state
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        staged.next_generation = staged.next_generation.wrapping_add(1);
        let snapshot = StagedScene::new(scene, self.scene_owner, staged.next_generation)?;
        // The pair region is never written by a kernel, so the device copy is
        // exactly the previous upload's prefix. Reuse it when the new prefix is
        // bit-identical; otherwise invalidate and rewrite the whole scene.
        let prefix = ScenePrefix::decide(staged.scene.as_ref(), &snapshot);
        #[cfg(test)]
        if prefix == ScenePrefix::Reused {
            self.scene_prefix_reuses
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        let from = match prefix {
            ScenePrefix::Reused => snapshot.id.points_off as usize,
            ScenePrefix::Invalidated => 0,
        };
        if from < scene.words.len() {
            self.queue.write_buffer(
                &self.scene_buf,
                from as u64 * F32_BYTES,
                bytemuck::cast_slice(&scene.words[from..]),
            );
        }
        let scene_id = snapshot.id;
        // The upload and its token are one state transition; no atomic flag can
        // race the snapshot stored alongside it.
        staged.scene = Some(snapshot);
        Ok(scene_id)
    }

    /// Write host-row-only uniforms; zero joints selects the compatibility path.
    fn write_params(&self, count: u32, points_off: u32, dt: f32) -> Result<(), GpuDispatchError> {
        // This path writes an empty element region. A particle with element
        // rows would make the kernel read element 0 for every CSR entry, so
        // reject it instead of staging a half-truth: element rows belong to
        // the packed-scene entry.
        {
            let staged = self
                .staged_state
                .lock()
                .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
            for systems in &staged.systems {
                for (body, system) in systems.iter().enumerate() {
                    if system.dof_kind == ornis_gpu_avbd::DOF_KIND_PARTICLE as f32
                        && system.row_count != 0.0
                    {
                        return Err(GpuDispatchError::UnsupportedParticleRow {
                            body,
                            row: "row_count",
                            value: system.row_count,
                        });
                    }
                }
            }
        }
        self.write_count_uniform([count, 0, points_off, 0, 0, 0, 0, 0]);
        self.write_dt_uniform(dt);
        Ok(())
    }

    /// Write uniforms for a packed scene, including device joint row assembly.
    fn write_packed_params(
        &self,
        count: u32,
        metadata: SceneMetadata,
        dt: f32,
    ) -> Result<(), GpuDispatchError> {
        self.write_count_uniform([
            count,
            metadata.joints_u32()?,
            metadata.points_off,
            metadata.joints_off,
            metadata.elements_off,
            metadata.elements,
            metadata.sides_off,
            metadata.sides,
        ]);
        self.write_dt_uniform(dt);
        Ok(())
    }

    // Eight scalars are the fixed 8-word count uniform, not a Rust data API.
    fn write_count_uniform(&self, words: [u32; 8]) {
        self.queue
            .write_buffer(&self.count_buf, 0, bytemuck::cast_slice(&words));
    }

    fn write_dt_uniform(&self, dt: f32) {
        self.queue
            .write_buffer(&self.dt_buf, 0, bytemuck::cast_slice(&[dt, 0.0, 0.0, 0.0]));
    }

    /// Record one primal dispatch into an already open compute pass.
    ///
    /// wgpu-core drains storage barriers before every dispatch, including
    /// dispatches inside one pass, so a caller may record several dependent
    /// dispatches back to back; the fused colour loop does exactly that.
    fn encode_primal_dispatch(
        &self,
        cpass: &mut wgpu::ComputePass<'_>,
        bind_group: &wgpu::BindGroup,
        groups: u32,
    ) {
        cpass.set_pipeline(&self.pipeline);
        cpass.set_bind_group(0, bind_group, &[]);
        cpass.dispatch_workgroups(groups, 1, 1);
    }

    /// Record one primal dispatch in its own compute pass.
    fn encode_primal_pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        bind_group: &wgpu::BindGroup,
        groups: u32,
    ) {
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("physics_avbd_multi_pass"),
            timestamp_writes: None,
        });
        self.encode_primal_dispatch(&mut cpass, bind_group, groups);
    }

    /// Record the slot-0 dispatch, used by the single-colour entries.
    fn encode_dispatch(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        groups: u32,
    ) -> Result<(), GpuDispatchError> {
        let slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let bind_group = self.color_bind_group(&slots, 0);
        self.encode_primal_pass(encoder, bind_group, groups);
        Ok(())
    }

    /// One full sweep round trip in a **single submission**: upload, dispatch
    /// and copy-to-readback, then one `poll` and one map.
    ///
    /// The previous shape submitted twice (`solve`, then `try_download`) and
    /// polled twice, which cost two fixed latencies per sweep — and the
    /// colour-ordered loop pays that per colour. Returns the raw
    /// `(deltas, ok_flags)` for the first `count` bodies.
    ///
    /// # Errors
    /// [`GpuDispatchError`] when the readback cannot be mapped.
    pub fn sweep_round_trip(
        &self,
        systems: &[GpuAvbdMultiSystem],
        rows: &[GpuAvbdRow],
        poses: &[GpuAvbdPose],
        scene: &crate::gpu::GpuContactScene,
        dt: f32,
    ) -> Result<(Vec<GpuBodyState>, Vec<f32>), GpuDispatchError> {
        let output =
            self.sweep_round_trip_impl(systems, rows, poses, MultiSweepMode::Direct(scene), dt)?;
        Ok((output.deltas, output.oks))
    }

    /// Sweep with a scene already staged by [`Self::upload_scene`].
    ///
    /// `scene_id` proves which upload owns the point-region offset; no scene
    /// words are hashed again for this colour.
    ///
    /// # Errors
    /// [`GpuDispatchError`] when the token is stale, systems do not match the
    /// scene, or readback cannot be mapped.
    pub fn sweep_round_trip_staged_scene(
        &self,
        systems: &[GpuAvbdMultiSystem],
        rows: &[GpuAvbdRow],
        poses: &[GpuAvbdPose],
        scene_id: GpuAvbdSceneId,
        dt: f32,
    ) -> Result<(Vec<GpuBodyState>, Vec<f32>), GpuDispatchError> {
        let output =
            self.sweep_round_trip_impl(systems, rows, poses, MultiSweepMode::Staged(scene_id), dt)?;
        Ok((output.deltas, output.oks))
    }

    fn sweep_round_trip_impl(
        &self,
        systems: &[GpuAvbdMultiSystem],
        rows: &[GpuAvbdRow],
        poses: &[GpuAvbdPose],
        mode: MultiSweepMode<'_>,
        dt: f32,
    ) -> Result<MultiSweepReadback, GpuDispatchError> {
        let count = systems.len();
        if count == 0 {
            return Ok(MultiSweepReadback::default());
        }
        self.upload(systems, rows)?;
        self.upload_poses(poses);
        let (scene_id, dual_metadata) = mode.stage(self)?;
        let scene_metadata = self.staged_scene_metadata(scene_id)?;
        self.write_packed_params(count as u32, scene_metadata, dt)?;
        let groups = multi_workgroups(
            count as u32,
            self.device.limits().max_compute_workgroups_per_dimension,
        )?;
        let live = count as u64;
        self.submit_round_trip(live, groups, dual_metadata)?;
        let (deltas, oks) = self.read_round_trip(live)?;
        let dual_scene = dual_metadata
            .map(|metadata| self.map_contact_dual_scene(metadata))
            .transpose()?;
        Ok(MultiSweepReadback {
            deltas,
            oks,
            dual_scene,
        })
    }

    /// Encode one primal pass, the optional duals and the readbacks, then submit.
    fn submit_round_trip(
        &self,
        live: u64,
        groups: u32,
        dual_metadata: Option<SceneMetadata>,
    ) -> Result<(), GpuDispatchError> {
        let slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_multi_round_trip"),
            });
        let bind_group = self.color_bind_group(&slots, 0);
        self.encode_primal_pass(&mut encoder, bind_group, groups);
        if let Some(metadata) = dual_metadata {
            self.encode_scene_dual_readback(&mut encoder, &slots, metadata)?;
        }
        // Copy only the live prefix: the deltas the kernel wrote and their flags.
        encoder.copy_buffer_to_buffer(
            &self.delta_buf,
            0,
            &self.readback_delta,
            0,
            live * super::GPU_BODY_STRIDE,
        );
        encoder.copy_buffer_to_buffer(&self.ok_buf, 0, &slots.readback_ok, 0, live * F32_BYTES);
        // The kernel integrated the pose; this copy is the once-per-step
        // readback the device loop is built around.
        #[cfg(test)]
        self.pose_readback_copies
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        encoder.copy_buffer_to_buffer(
            &self.pose_buf,
            0,
            &self.readback_poses,
            0,
            live * GpuAvbdPose::STRIDE,
        );
        self.queue.submit([encoder.finish()]);
        super::wait_for_device(&self.device)
    }

    /// Map the delta and `ok` readbacks of the last [`Self::submit_round_trip`].
    fn read_round_trip(
        &self,
        live: u64,
    ) -> Result<(Vec<GpuBodyState>, Vec<f32>), GpuDispatchError> {
        let slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let delta_span = live * super::GPU_BODY_STRIDE;
        let delta_slice = self.readback_delta.slice(0..delta_span);
        let ok_slice = slots.readback_ok.slice(0..live * F32_BYTES);
        super::await_map(&self.device, &delta_slice)?;
        if let Err(e) = super::await_map(&self.device, &ok_slice) {
            self.readback_delta.unmap();
            return Err(e);
        }
        let (deltas, oks) = match (delta_slice.get_mapped_range(), ok_slice.get_mapped_range()) {
            (Ok(delta_view), Ok(ok_view)) => {
                let d = bytemuck::cast_slice(&delta_view).to_vec();
                let o = bytemuck::cast_slice(&ok_view).to_vec();
                drop(delta_view);
                drop(ok_view);
                (d, o)
            }
            _ => {
                self.readback_delta.unmap();
                slots.readback_ok.unmap();
                return Err(GpuDispatchError::CallbackLost);
            }
        };
        self.readback_delta.unmap();
        slots.readback_ok.unmap();
        Ok((deltas, oks))
    }

    /// Download per-body deltas + breakdown flags. See [`WgpuAvbdSolver::try_download`].
    ///
    /// # Errors
    /// [`GpuDispatchError`] when either device mapping or either mapped-range view fails.
    pub fn try_download(&self) -> Result<(Vec<GpuBodyState>, Vec<f32>), GpuDispatchError> {
        let live = self.max_bodies.next_power_of_two().max(MIN_BUFFER_CAP) as u64;
        {
            let slots = self
                .color_slots
                .lock()
                .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("physics_avbd_multi_dl"),
                });
            encoder.copy_buffer_to_buffer(
                &self.delta_buf,
                0,
                &self.readback_delta,
                0,
                live * super::GPU_BODY_STRIDE,
            );
            encoder.copy_buffer_to_buffer(&self.ok_buf, 0, &slots.readback_ok, 0, live * F32_BYTES);
            self.queue.submit([encoder.finish()]);
        }
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        self.read_round_trip(live)
    }

    /// Run `iters` primal sweeps back to back in **one** command buffer.
    ///
    /// This is a submission-cost probe, **not** an AVBD solver loop: every
    /// dispatch reuses the same staged systems and rows, and no dual update or
    /// penalty ramp runs between dispatches. The kernel does rebuild its
    /// residual from the live pose, so the sweeps keep integrating, but there
    /// is no convergence guarantee beyond what fixed-penalty primal sweeps
    /// give. For an actual solve use the engine's fused multi-colour sweep
    /// ([`WgpuAvbdMultiSolver::sweep_color_iterations`]).
    ///
    /// One submission is what makes the batch cheap — a per-iteration
    /// `submit` + `poll` costs ~1 ms regardless of scene size, which is more
    /// than a whole CPU step at small body counts.
    ///
    /// This method is host-rows-only: staged systems must have zero
    /// `pair_count`.
    ///
    /// # Errors
    /// Returns [`GpuDispatchError::SceneRequired`] when the last upload contains
    /// device-scene pair ranges.
    pub fn solve_iterations(
        &self,
        count: u32,
        dt: f32,
        iters: u32,
    ) -> Result<(), GpuDispatchError> {
        self.ensure_host_rows_only()?;
        self.solve_iterations_with_points_off(count, dt, iters, 0)
    }

    /// Run `iters` sweeps in one submission, rebuilding contacts from `scene`.
    ///
    /// Same frozen-row caveat as [`Self::solve_iterations`]: this is a
    /// submission-cost probe, not an AVBD solver loop (no dual update or
    /// penalty ramp between dispatches).
    ///
    /// # Errors
    /// Returns an error when the packed scene cannot be staged.
    pub fn solve_iterations_scene(
        &self,
        count: u32,
        dt: f32,
        iters: u32,
        scene: &crate::gpu::GpuContactScene,
    ) -> Result<(), GpuDispatchError> {
        let scene_id = self.upload_scene(scene)?;
        let points_off = self.validate_staged_scene(scene_id)?;
        self.solve_iterations_with_points_off(count, dt, iters, points_off)
    }

    fn solve_iterations_with_points_off(
        &self,
        count: u32,
        dt: f32,
        iters: u32,
        points_off: u32,
    ) -> Result<(), GpuDispatchError> {
        if count == 0 || iters == 0 {
            return Ok(());
        }
        let groups = multi_workgroups(
            count,
            self.device.limits().max_compute_workgroups_per_dimension,
        )?;
        self.write_params(count, points_off, dt)?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_multi_iters"),
            });
        // One pass per iteration: wgpu-core drains the needed storage
        // barriers before each dispatch (also inside a pass), so the next
        // dispatch observes the poses the previous one wrote.
        let slots = self
            .color_slots
            .lock()
            .map_err(|_| GpuDispatchError::SceneStatePoisoned)?;
        let bind_group = self.color_bind_group(&slots, 0);
        for _ in 0..iters {
            self.encode_primal_pass(&mut encoder, bind_group, groups);
        }
        drop(slots);
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        Ok(())
    }

    /// Run one AVBD primal sweep on the device and fold the solved deltas
    /// back into `bodies`.
    ///
    /// This is the device half of a rung-3 iteration: the caller stages the
    /// per-body systems (inertial block + residual, see
    /// `AvbdEngine::gpu_avbd_multi_systems`) plus their scalar rows, and this
    /// method dispatches `cs_main_multi`, reads the deltas back and applies
    /// them exactly as the CPU `solve_body` does — `position += dx` and
    /// `orientation = exp(dx_ang/2) * q`, skipping bodies whose dense LDL
    /// reported breakdown.
    ///
    /// The host still owns the iterations; this primal-only API leaves any dual
    /// update to the caller. The single-colour staged API combines primal with
    /// contact/joint duals, and the engine uses the unified multi-colour entry.
    /// The point of this slice is one sweep with **per-body CSR row ranges**
    /// (`row_start`/`row_count`), so a body touches only its own rows instead
    /// of scanning every constraint in the scene.
    ///
    /// Returns the number of bodies the device actually updated.
    ///
    /// # Errors
    /// [`GpuDispatchError`] on a readback mapping failure.
    pub fn sweep_body_deltas(
        &self,
        bodies: &mut [RigidBody],
        input: GpuAvbdSceneInput<'_>,
        active: &[bool],
        dt: f32,
    ) -> Result<usize, GpuDispatchError> {
        self.sweep_body_deltas_impl(bodies, input, active, dt)
    }

    // qual:api — public single-colour staged compatibility entry used by low-level callers and tests.
    /// Apply one sweep using a scene already staged by [`Self::upload_scene`].
    ///
    /// Systems and poses are still refreshed for the current colour. This
    /// avoids re-packing and re-uploading unchanged pair/point data per colour.
    ///
    /// # Errors
    /// [`GpuDispatchError`] on invalid scene offsets or a readback failure.
    pub fn sweep_body_deltas_staged_scene(
        &self,
        bodies: &mut [RigidBody],
        input: GpuAvbdStagedInput<'_>,
        scene_id: GpuAvbdSceneId,
        active: &[bool],
        dt: f32,
    ) -> Result<usize, GpuDispatchError> {
        if input.systems.is_empty() {
            return Ok(0);
        }
        let (_deltas, oks) = self.sweep_round_trip_staged_scene(
            input.systems,
            input.rows,
            input.poses,
            scene_id,
            dt,
        )?;
        self.apply_device_poses(bodies, None, input.systems.len(), &oks, active)
    }

    fn sweep_body_deltas_impl(
        &self,
        bodies: &mut [RigidBody],
        input: GpuAvbdSceneInput<'_>,
        active: &[bool],
        dt: f32,
    ) -> Result<usize, GpuDispatchError> {
        if input.systems.is_empty() {
            return Ok(0);
        }
        // One submission for upload + dispatch + readback (see
        // `sweep_round_trip`): the colour loop pays this per colour, so a
        // second submission here doubles the fixed latency per sweep.
        let (_deltas, oks) =
            self.sweep_round_trip(input.systems, input.rows, input.poses, input.scene, dt)?;
        self.apply_device_poses(bodies, None, input.systems.len(), &oks, active)
    }

    fn apply_device_poses(
        &self,
        bodies: &mut [RigidBody],
        particles: Option<&mut [GpuAvbdPose]>,
        count: usize,
        oks: &[f32],
        active: &[bool],
    ) -> Result<usize, GpuDispatchError> {
        // The kernel already integrated the pose; adopt it instead of
        // re-applying the delta on the host. That is what lets a device loop
        // run several sweeps without returning in between.
        let device_poses = self.read_poses(count)?;
        let mut particles = particles;
        let mut updated = 0usize;
        for h in 0..count {
            // An empty `oks` means the caller has no per-body gate: a loop
            // adopting the pose accumulated over several iterations must keep
            // a body whose last LDL broke (the kernel left its earlier pose).
            if oks.get(h).is_some_and(|ok| *ok <= GPU_BOOL_THRESHOLD) {
                // Device breakdown: the CPU sweep leaves the pose untouched.
                continue;
            }
            // A body the CPU sweep would skip (static, kinematic, sleeping)
            // must not move even when its system solved: joint rows can give
            // a static anchor full rank, so `ok` alone is not the gate.
            if !active.get(h).copied().unwrap_or(false) {
                continue;
            }
            let Some(pose) = device_poses.get(h) else {
                continue;
            };
            if let Some(body) = bodies.get_mut(h) {
                body.position = glam::Vec3::from_array(pose.position);
                body.orientation = glam::Quat::from_array(pose.orientation);
                updated += 1;
            } else if let Some(slice) = particles.as_deref_mut()
                && let Some(slot) = slice.get_mut(h - bodies.len())
            {
                // Particle vertices integrate position only; the orientation
                // lanes read back what was uploaded (identity).
                *slot = *pose;
                updated += 1;
            }
        }
        Ok(updated)
    }
}

#[cfg(test)]
mod scene_capacity_tests {
    use super::*;

    #[test]
    fn rounding_is_clamped_to_the_device_limit() {
        let cap = super::scene_buffer_cap(200, 200 * super::F32_BYTES)
            .expect("the unrounded scene fits exactly");
        assert_eq!(cap, 200 * super::F32_BYTES);
        assert!(super::scene_buffer_cap(201, 200 * super::F32_BYTES).is_err());
    }

    #[test]
    fn colour_slot_bytes_report_typed_capacity_errors() {
        assert_eq!(slot_bytes(100, 2, 250, "slots").unwrap(), 200);
        assert!(matches!(
            slot_bytes(100, 3, 250, "slots"),
            Err(GpuDispatchError::CapacityExceeded {
                resource: "slots",
                needed: 300,
                capacity: 250,
            })
        ));
        assert!(matches!(
            slot_bytes(u64::MAX, 2, u64::MAX, "slots"),
            Err(GpuDispatchError::CapacityExceeded {
                resource: "slots",
                needed: u64::MAX,
                ..
            })
        ));
    }

    #[test]
    fn colour_slot_plan_rejects_unaligned_systems_stride() {
        let bodies = MIN_BUFFER_CAP;
        let systems = bodies as u64 * GPU_AVBD_MULTI_SYSTEM_STRIDE;
        // An alignment that does not divide the systems stride trips the
        // systems check in both debug and release builds.
        let alignment = systems + 1;
        assert!(matches!(
            color_slot_sizes(bodies, MIN_BUFFER_CAP, u64::MAX, alignment),
            Err(GpuDispatchError::SlotAlignment {
                slot: "systems",
                stride,
                alignment: reported,
            }) if stride == systems && reported == alignment
        ));
    }

    #[test]
    fn colour_slot_plan_rejects_unaligned_rows_stride() {
        let bodies = MIN_BUFFER_CAP;
        let systems = bodies as u64 * GPU_AVBD_MULTI_SYSTEM_STRIDE;
        let rows = bodies as u64 * GPU_AVBD_ROW_STRIDE;
        // The systems stride is an exact multiple while rows is not.
        let alignment = systems;
        assert!(!rows.is_multiple_of(alignment));
        assert!(matches!(
            color_slot_sizes(bodies, bodies, u64::MAX, alignment),
            Err(GpuDispatchError::SlotAlignment {
                slot: "rows",
                stride,
                alignment: reported,
            }) if stride == rows && reported == alignment
        ));
    }

    #[test]
    fn colour_slot_plan_accepts_aligned_and_zero_caps() {
        let sizes = color_slot_sizes(MIN_BUFFER_CAP, MIN_BUFFER_CAP, u64::MAX, 256)
            .expect("minimum capacity is 256-byte aligned");
        assert!(sizes.systems.is_multiple_of(256));
        assert!(sizes.rows.is_multiple_of(256));
        assert!(sizes.indices.is_multiple_of(256));
        let empty = color_slot_sizes(0, 0, 1024, 256).expect("zero caps are valid");
        assert_eq!(empty.systems, 0);
        assert_eq!(empty.rows, 0);
        assert_eq!(empty.oks, 0);
    }

    #[test]
    fn colour_slot_plan_reports_overflow_as_capacity_errors() {
        assert!(matches!(
            color_slot_sizes(usize::MAX, 0, u64::MAX, 256),
            Err(GpuDispatchError::CapacityExceeded {
                resource: "systems binding size",
                needed: u64::MAX,
                ..
            })
        ));
        assert!(matches!(
            color_slot_sizes(0, usize::MAX, u64::MAX, 256),
            Err(GpuDispatchError::CapacityExceeded {
                resource: "rows binding size",
                needed: u64::MAX,
                ..
            })
        ));
    }
}

#[cfg(test)]
mod inertia_parity_tests {
    use super::*;
    use crate::avbd::{quat_integrate, world_inertia};
    use crate::body::RigidBody;
    use crate::engine::PhysicsEngine;
    use glam::{Quat, Vec3};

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

#[cfg(test)]
mod scene_prefix_tests {
    use super::*;
    use crate::gpu::avbd_scene::tests::pair;
    use crate::gpu::{GpuContactPoint, GpuContactScene};

    fn device() -> Option<(std::sync::Arc<wgpu::Device>, std::sync::Arc<wgpu::Queue>)> {
        let mut limits = wgpu::Limits::downlevel_defaults();
        limits.max_storage_buffers_per_shader_stage = MULTI_REQUIRED_STORAGE_BUFFERS;
        let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
        Some((
            std::sync::Arc::new(context.device),
            std::sync::Arc::new(context.queue),
        ))
    }

    fn solver(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        scene_words: usize,
    ) -> WgpuAvbdMultiSolver {
        WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 64, 64, scene_words)
            .expect("multi solver")
    }

    fn point(lam: f32) -> GpuContactPoint {
        GpuContactPoint {
            ra: [0.1, 0.0, 0.0],
            rb: [-0.1, 0.0, 0.0],
            lam: [lam, 0.2, 0.0],
            pen: [100.0, 10.0, 10.0],
            stuck: true,
            roll_lam: [0.1, -0.2, 0.3],
        }
    }

    /// Copy `bytes` from a device buffer into its readback twin and map them.
    fn readback_words(
        solver: &WgpuAvbdMultiSolver,
        source: &wgpu::Buffer,
        target: &wgpu::Buffer,
        bytes: u64,
    ) -> Vec<f32> {
        let mut encoder = solver
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("staging_readback"),
            });
        encoder.copy_buffer_to_buffer(source, 0, target, 0, bytes);
        solver.queue.submit([encoder.finish()]);
        super::super::wait_for_device(&solver.device).expect("device wait");
        let slice = target.slice(0..bytes);
        super::super::await_map(&solver.device, &slice).expect("map readback");
        let words = match slice.get_mapped_range() {
            Ok(view) => bytemuck::cast_slice(&view).to_vec(),
            Err(_) => panic!("readback must map"),
        };
        target.unmap();
        words
    }

    /// Read the first `words` words of the device scene buffer back.
    fn device_scene_words(solver: &WgpuAvbdMultiSolver, words: usize) -> Vec<f32> {
        readback_words(
            solver,
            &solver.scene_buf,
            &solver.readback_scene,
            words as u64 * F32_BYTES,
        )
    }

    /// The pair region is cached across uploads by exact content; any change
    /// to it invalidates the cache and rewrites from word 0, while point-only
    /// changes keep the prefix and write just the mutable tail.
    #[test]
    fn pair_prefix_is_reused_until_its_content_changes() {
        let Some((device, queue)) = device() else {
            return;
        };
        let mut scene = GpuContactScene::pack(
            &[pair(0, 1, 0, 1), pair(1, 2, 1, 1)],
            &[point(-1.0), point(0.5)],
        )
        .expect("valid scene");
        let solver = solver(device, queue, 256);
        solver.upload_scene(&scene).expect("first upload");
        assert_eq!(solver.scene_prefix_reuses(), 0, "nothing to reuse yet");
        let first = device_scene_words(&solver, scene.words.len());
        assert_eq!(first, scene.words);

        // Identical scene: the pair prefix is reused, the tail is rewritten.
        solver.upload_scene(&scene).expect("identical upload");
        assert_eq!(solver.scene_prefix_reuses(), 1);
        assert_eq!(
            device_scene_words(&solver, scene.words.len()),
            scene.words,
            "reuse must leave the device scene bit-identical"
        );

        // Point-only change: prefix unchanged, so it is still reused.
        scene.words[scene.points_off + super::super::avbd_scene::POINT_LAM] += 1.0;
        solver.upload_scene(&scene).expect("point upload");
        assert_eq!(solver.scene_prefix_reuses(), 2);
        assert_eq!(device_scene_words(&solver, scene.words.len()), scene.words);

        // Pair change: invalidation, full rewrite.
        scene.words[super::super::avbd_scene::PAIR_GAP] += 1.0;
        solver.upload_scene(&scene).expect("pair upload");
        assert_eq!(
            solver.scene_prefix_reuses(),
            2,
            "a changed pair word must invalidate the cached prefix"
        );
        assert_eq!(device_scene_words(&solver, scene.words.len()), scene.words);

        // Topology change (one more pair) moves `points_off`: invalidated too.
        let mut grown = GpuContactScene::pack(
            &[pair(0, 1, 0, 1), pair(1, 2, 1, 1), pair(0, 2, 2, 1)],
            &[point(-1.0), point(0.5), point(0.25)],
        )
        .expect("valid grown scene");
        grown.words[..scene.points_off].copy_from_slice(&scene.words[..scene.points_off]);
        solver.upload_scene(&grown).expect("grown upload");
        assert_eq!(solver.scene_prefix_reuses(), 2);
        assert_eq!(device_scene_words(&solver, grown.words.len()), grown.words);

        // Pair-only scene: a reused prefix with no mutable tail writes nothing.
        let pair_only = GpuContactScene::pack(&[pair(0, 1, 0, 0)], &[]).expect("pair-only scene");
        solver.upload_scene(&pair_only).expect("pair-only upload");
        let reuses = solver.scene_prefix_reuses();
        solver
            .upload_scene(&pair_only)
            .expect("pair-only re-upload");
        assert_eq!(solver.scene_prefix_reuses(), reuses + 1);
        assert_eq!(
            device_scene_words(&solver, pair_only.words.len()),
            pair_only.words
        );
    }

    /// The batched pose upload writes the kernel's exact 8-word layout,
    /// including the zero pad lane, for every body.
    #[test]
    fn batched_pose_upload_writes_the_kernel_layout() {
        let Some((device, queue)) = device() else {
            return;
        };
        let solver = solver(device, queue, 64);
        let poses = [
            GpuAvbdPose::new([1.0, 2.0, 3.0], [0.0, 0.0, 0.0, 1.0]),
            GpuAvbdPose::new([-4.0, 5.5, 0.25], [0.5, -0.5, 0.5, 0.5]),
        ];
        solver.upload_poses(&poses);
        let bytes = poses.len() as u64 * GpuAvbdPose::STRIDE;
        let words = readback_words(&solver, &solver.pose_buf, &solver.readback_poses, bytes);
        assert_eq!(
            words,
            vec![
                1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 0.0, 1.0, //
                -4.0, 5.5, 0.25, 0.0, 0.5, -0.5, 0.5, 0.5
            ]
        );
    }

    /// The prefix cache assumes no kernel writes the pair region. Pin it: a
    /// device dual update may change point and joint state, never a pair word.
    #[test]
    fn device_dual_update_leaves_the_pair_region_untouched() {
        let Some((device, queue)) = device() else {
            return;
        };
        let scene =
            GpuContactScene::pack(&[pair(0, 1, 0, 1)], &[point(-1.0)]).expect("valid scene");
        let solver = solver(device, queue, 256);
        let bodies = [
            RigidBody::new_box(glam::Vec3::ZERO, glam::Vec3::splat(0.5), 1.0),
            RigidBody::new_box(glam::Vec3::new(0.0, 1.0, 0.0), glam::Vec3::splat(0.5), 1.0),
        ];
        let systems: Vec<_> = bodies
            .iter()
            .map(|body| {
                let mut system =
                    GpuAvbdMultiSystem::from_body_state(GpuAvbdMass::from_body(body), body, 0, 0);
                system.pair_start = 0.0;
                system.pair_count = 1.0;
                system
            })
            .collect();
        solver.upload(&systems, &[]).expect("systems");
        let poses: Vec<_> = bodies
            .iter()
            .map(|body| GpuAvbdPose::new(body.position.to_array(), body.orientation.to_array()))
            .collect();
        solver.upload_poses(&poses);
        let scene_id = solver.upload_scene(&scene).expect("scene");
        solver.dual_update_scene(scene_id).expect("dual dispatch");
        let prefix = solver.staged_pair_words(scene_id).expect("staged prefix");
        assert_eq!(
            device_scene_words(&solver, prefix.len()),
            prefix,
            "the dual kernel must not write the pair region"
        );
    }
}

#[cfg(test)]
mod element_range_tests {
    use super::{ElementIncidence, element_range_check};
    use crate::gpu::GpuContactSceneError;

    /// Two edge records over vertices `[[0, 1], [1, 2]]`; vertex `1` owns both.
    fn edges() -> Vec<Vec<u32>> {
        vec![vec![0, 1], vec![1, 2]]
    }

    fn incidence<'a>(vertices: &'a [Vec<u32>], words: &'a [f32]) -> ElementIncidence<'a> {
        ElementIncidence {
            vertices,
            words,
            len: words.len(),
            elements_off: 0,
        }
    }

    #[test]
    fn accepts_a_range_that_names_this_vertex() {
        let (vertices, words) = (edges(), [0.0f32, 1.0]);
        assert_eq!(
            element_range_check(1, 0.0, 2.0, &incidence(&vertices, &words)),
            Ok(())
        );
    }

    #[test]
    fn rejects_non_exact_range_words() {
        let (vertices, words) = (edges(), [0.0f32]);
        assert_eq!(
            element_range_check(1, 0.5, 1.0, &incidence(&vertices, &words)),
            Err(GpuContactSceneError::ElementRangeNotExact { body: 1 })
        );
    }

    #[test]
    fn rejects_a_range_past_the_incidence_list() {
        let (vertices, words) = (edges(), [0.0f32, 1.0]);
        assert_eq!(
            element_range_check(1, 0.0, 3.0, &incidence(&vertices, &words)),
            Err(GpuContactSceneError::ElementRangeOutOfBounds {
                body: 1,
                start: 0,
                count: 3,
                incidence: 2,
            })
        );
    }

    #[test]
    fn rejects_an_element_that_does_not_name_this_vertex() {
        let (vertices, words) = (edges(), [0.0f32]);
        assert_eq!(
            element_range_check(2, 0.0, 1.0, &incidence(&vertices, &words)),
            Err(GpuContactSceneError::ElementVertexMismatch {
                body: 2,
                element: 0,
            })
        );
    }

    #[test]
    fn rejects_a_malformed_incidence_entry() {
        let (vertices, words) = (edges(), [7.0f32]);
        assert_eq!(
            element_range_check(1, 0.0, 1.0, &incidence(&vertices, &words)),
            Err(GpuContactSceneError::MalformedElementRegion {
                elements_off: 0,
                words: 1,
            })
        );
    }
}
