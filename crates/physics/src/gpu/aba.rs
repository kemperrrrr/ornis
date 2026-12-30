// qual:allow(srp, file_length=850) reason: "one staging module: the chain words, the partial uploads of the no-readback path, the solver and its device gate share one record contract"
// qual:allow(srp, max_independent_clusters=5) reason: "staging, the device solver, the pose records and the round-trip tests are the groups of one contract"
//! GPU ragdoll chain step: staging of one Featherstone chain and the device
//! solver over `ornis_gpu_avbd::aba`'s `cs_main_chain`.
//!
//! The kernel is the ABA step of [`FeatherstoneEngine`] plus the ragdoll
//! drive of the app's `ragdoll_sync` (the hinge servo target projected from
//! the animated local rotation), one invocation per chain. This module packs
//! the engine's links into the kernel's word records ([`GpuAbaChain`]),
//! uploads them, dispatches the translated WGSL and reads the state back for
//! the parity gate. The chain stays device-resident between dispatches; only
//! [`WgpuAbaSolver::try_download`] and [`WgpuAbaSolver::try_download_pose`]
//! copy it back (tests and tooling, never the frame path).
//!
//! Slice scope: revolute/fixed joints and a floating root; external contact
//! impulses stage into the state record ([`GpuAbaChain::apply_impulse`]) and
//! the floating root's servo tether and the CPU `resync_coordinates` are part
//! of the kernel step.

use glam::{Quat, Vec3};

use crate::articulated::{FeatherstoneEngine, Link, LinkJoint};
use crate::gpu::GpuDispatchError;
use crate::joint::{JointMotor, MotorKind, MotorModel};

use ornis_gpu_avbd::aba::{
    ABA_CONSTANTS, ABA_PARAMS, ABA_POSE, ABA_SCRATCH, ABA_STATE, C_AXIS, C_DAMPING, C_DRIVE_AXIS,
    C_DRIVE_STIFF, C_FRICTION, C_INERTIA, C_KIND, C_LIM_HI, C_LIM_LO, C_LIMIT, C_LINEAR, C_MASS,
    C_MOTOR_DAMP, C_MOTOR_MAX, C_PARENT, C_POSE_PARENT, C_POSE_SCALE, C_POSE_SLOT, C_QOFF, C_REF,
    C_REL_P, C_REL_Q, C_REST_R, C_RPJ, C_S0, C_SANG, C_SPEC, C_SPEC_KIND, C_TETHER_P, C_TETHER_Q,
    C_WORDS, KIND_FIXED, KIND_FLOATING, KIND_REVOLUTE, L_WORDS, NONE, P_DT, P_GRAVITY, P_LINKS,
    P_ORDER, P_ORDER_BASE, P_POSE_JOINTS, P_SCRATCH, POSE_WORDS, S_ANGVEL, S_ANIM, S_EXT_ANG,
    S_EXT_LIN, S_LINVEL, S_POS, S_Q, S_QD, S_QUAT, S_SERVO, S_SERVO_DAMP, S_SERVO_KIND,
    S_SERVO_MAX, S_SERVO_MODEL, S_SERVO_POS, S_SERVO_STIFF, S_SERVO_TVEL, S_TORQUE, S_WEIGHT,
    S_WORDS, T_WORDS,
};

/// Entry point of the translated chain kernel.
pub const ABA_CHAIN_ENTRY: &str = "cs_main_chain";

/// Chain kernel WGSL, translated from Rust through LLVM IR (artifact
/// `aba_generated.wgsl`). Pure (no device) so tests pin it without an
/// adapter.
pub fn aba_chain_wgsl() -> String {
    include_str!("aba_generated.wgsl").to_owned()
}

/// Per-bone drive binding of the ragdoll servos, indexed like the chain's
/// links (`docs/ragdoll-design.md` §4.2): the skeleton rest rotation and the
/// bone's hinge axis are the projection frame, and the motor numbers mirror
/// [`ornis_animation::RagdollMotor`].
///
/// [`ornis_animation::RagdollMotor`]: https://docs.rs/ornis-animation
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuDriveBone {
    /// Skeleton rest rotation of the bone's joint (model space).
    pub rest_rotation: Quat,
    /// Hinge axis in the bone's bind frame.
    pub axis: Vec3,
    /// Servo stiffness (1/s²; the app's `DRIVE_STIFFNESS`).
    pub stiffness: f32,
    /// Servo damping.
    pub damping: f32,
    /// Servo torque budget.
    pub max_torque: f32,
}

impl Default for GpuDriveBone {
    fn default() -> Self {
        Self {
            rest_rotation: Quat::IDENTITY,
            axis: Vec3::ZERO,
            stiffness: 0.0,
            damping: 0.0,
            max_torque: 0.0,
        }
    }
}

/// One tick of ragdoll drive input, indexed like the chain's links: the
/// animated local rotations and live blend weights the sample stage records
/// in `RagdollBlend`, plus the per-bone drive bindings.
#[derive(Debug, Clone, Copy, Default)]
pub struct GpuDriveTick<'a> {
    /// Animated local rotation per link (`RagdollBlend::anim_rotations`).
    pub anim_rotations: &'a [Quat],
    /// Live blend weight per link, mapped from the joint weights of
    /// `RagdollBlend::weights` (indexed by link, not by joint). The kernel
    /// clamps it into `Clamped01` when it writes the IK pose record.
    pub weights: &'a [f32],
    /// Per-bone drive binding.
    pub bones: &'a [GpuDriveBone],
}

/// Skeleton binding of one bone's pose record (indexed like the chain's
/// links): the output joint slot, the parent bone and the parent's
/// accumulated bind scale. Mirrors the §4.1 inverse seam of
/// `sample_local_into` (`docs/ragdoll-design.md`): the parent scale is the
/// factor `bind_worlds` folded into the bind frames, divided out again here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GpuPoseBinding {
    /// Skeleton joint slot of the bone's record
    /// (`ornis_gpu_avbd::aba::NONE` disables the bone's record).
    pub joint: u32,
    /// Parent bone index (`None` at the chain root).
    pub parent: Option<usize>,
    /// Accumulated bind scale of the parent bone. Ignored at the chain root,
    /// which has no parent frame.
    pub parent_scale: Vec3,
}

impl Default for GpuPoseBinding {
    fn default() -> Self {
        Self {
            joint: NONE,
            parent: None,
            parent_scale: Vec3::ONE,
        }
    }
}

/// Pose output staging of one chain: the per-bone skeleton bindings and the
/// joint count the output records are cleared against. `joints == 0` (the
/// default) disables the pose write.
#[derive(Debug, Clone, Copy, Default)]
pub struct GpuPoseInput<'a> {
    /// Per-bone binding, indexed like the chain's links: the parents form a
    /// forest rooted in the chain (validated by [`GpuAbaChain::set_pose`]).
    pub bindings: &'a [GpuPoseBinding],
    /// Skeleton joint count of the output records.
    pub joints: u32,
}

/// Word records of one chain staged for the device kernel: dispatch
/// parameters, the per-link constant joint frames and the live state.
///
/// [`GpuAbaChain::capture`] mirrors [`FeatherstoneEngine`]'s links exactly
/// (the assembly constants the engine resolved, not a re-derivation), so a
/// device step is comparable to a CPU step link by link. The capture is a
/// snapshot: a floating root's tether pose is taken from the link at
/// capture time; a host that moves the tether afterwards writes it with
/// [`GpuAbaChain::set_tether_pose`] instead of recapturing.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuAbaChain {
    /// Number of links.
    pub link_count: usize,
    /// Outward link order (parents first).
    pub order: Vec<u32>,
    /// Dispatch parameter words (`P_*`).
    pub params: Vec<u32>,
    /// Per-link constant records (`C_WORDS` each).
    pub constants: Vec<u32>,
    /// Per-link state records (`S_WORDS` each).
    pub state: Vec<u32>,
}

/// Words of the dispatch parameter block before the order array.
const PARAM_WORDS: usize = P_ORDER_BASE as usize;
/// Bytes per storage word.
const WORD_BYTES: u64 = 4;
/// Drive lanes of a state record: the animated rotation and the live weight.
const DRIVE_LANES: std::ops::Range<u32> = S_ANIM..S_WEIGHT + 1;
/// Weight lane of a state record, uploaded alone when `S_ANIM` comes from the GPU sample.
const WEIGHT_LANES: std::ops::Range<u32> = S_WEIGHT..S_WEIGHT + 1;
/// Words in one animation quaternion copied into `S_ANIM`.
const ANIM_QUAT_WORDS: u64 = 4;
/// One-shot impulse lanes of a state record: angular then linear.
const IMPULSE_LANES: std::ops::Range<u32> = S_EXT_ANG..S_WORDS;
/// Tether lanes of a constant record: target position then rotation.
const TETHER_LANES: std::ops::Range<u32> = C_TETHER_P..C_DRIVE_AXIS;

impl GpuAbaChain {
    /// Stages `engine`'s chain plus the drive inputs of one tick.
    pub fn capture(engine: &FeatherstoneEngine, drive: &GpuDriveTick<'_>) -> Self {
        let links = engine.links_view();
        let link_count = links.len();
        let mut order = Vec::with_capacity(link_count);
        for &index in engine.order_view() {
            order.push(index as u32);
        }
        let mut params = vec![0u32; PARAM_WORDS];
        params[P_LINKS as usize] = link_count as u32;
        params[P_SCRATCH as usize] = 0;
        params[P_ORDER as usize] = P_ORDER_BASE;
        params[P_POSE_JOINTS as usize] = 0;
        let gravity = engine.gravity();
        params[P_GRAVITY as usize] = gravity.x.to_bits();
        params[P_GRAVITY as usize + 1] = gravity.y.to_bits();
        params[P_GRAVITY as usize + 2] = gravity.z.to_bits();
        let mut constants = vec![0u32; link_count * C_WORDS as usize];
        let mut state = vec![0u32; link_count * S_WORDS as usize];
        for (index, link) in links.iter().enumerate() {
            stage_constant(&mut constants, index, link, drive);
            stage_state(&mut state, index, link, drive);
            stage_pose_defaults(&mut constants, index);
        }
        Self {
            link_count,
            order,
            params,
            constants,
            state,
        }
    }

    /// Replaces the per-tick drive input (animated local rotations and live
    /// weights) without touching the simulated state: the next upload carries
    /// the new tick, the chain stays where it is.
    // qual:allow(complexity, magic_numbers) reason: "the quaternion lanes of the anim record"
    pub fn set_drive(&mut self, drive: &GpuDriveTick<'_>) {
        for index in 0..self.link_count {
            let base = index * S_WORDS as usize;
            let anim = drive
                .anim_rotations
                .get(index)
                .copied()
                .unwrap_or(Quat::IDENTITY);
            record_f32(&mut self.state, base, S_ANIM, anim.x);
            record_f32(&mut self.state, base, S_ANIM + 1, anim.y);
            record_f32(&mut self.state, base, S_ANIM + 2, anim.z);
            record_f32(&mut self.state, base, S_ANIM + 3, anim.w);
            record_f32(
                &mut self.state,
                base,
                S_WEIGHT,
                drive.weights.get(index).copied().unwrap_or(0.0),
            );
        }
    }

    /// Stages the pose output binding ([`GpuPoseInput`]): per bone its
    /// skeleton joint slot, parent and parent bind scale, and the joint count
    /// the kernel clears the records against. Constants only — the simulated
    /// state is untouched; call once per assembled skeleton, not per tick.
    ///
    /// # Panics
    /// When a binding names a joint slot outside `pose.joints`, a parent
    /// outside the chain, or the parent references form a self loop or a
    /// cycle (the kernel walks them as a forest).
    pub fn set_pose(&mut self, pose: &GpuPoseInput<'_>) {
        assert!(
            pose.bindings
                .iter()
                .all(|binding| binding.joint == NONE || binding.joint < pose.joints),
            "pose binding names a joint outside the staged record range"
        );
        for index in 0..self.link_count {
            let mut at = index;
            let mut hops = 0;
            while let Some(parent) = pose.bindings.get(at).and_then(|binding| binding.parent) {
                assert!(
                    parent < self.link_count,
                    "pose binding {at} names parent {parent} outside the chain of {} links",
                    self.link_count
                );
                assert!(parent != at, "pose binding {at} is its own parent");
                at = parent;
                hops += 1;
                assert!(
                    hops <= self.link_count,
                    "pose bindings form a parent cycle through link {index}"
                );
            }
        }
        self.params[P_POSE_JOINTS as usize] = pose.joints;
        for index in 0..self.link_count {
            let binding = pose.bindings.get(index).copied().unwrap_or_default();
            let base = index * C_WORDS as usize;
            record_u32(
                &mut self.constants,
                base,
                C_POSE_PARENT,
                binding.parent.map_or(NONE, |parent| parent as u32),
            );
            record_f32(
                &mut self.constants,
                base,
                C_POSE_SCALE,
                binding.parent_scale.x,
            );
            record_f32(
                &mut self.constants,
                base,
                C_POSE_SCALE + 1,
                binding.parent_scale.y,
            );
            record_f32(
                &mut self.constants,
                base,
                C_POSE_SCALE + 2,
                binding.parent_scale.z,
            );
            record_u32(&mut self.constants, base, C_POSE_SLOT, binding.joint);
        }
    }

    /// Stages a new tether target for the floating root `link`: the pose the
    /// kernel's PD pull drives the base toward (`C_TETHER_P`/`C_TETHER_Q`),
    /// replacing the one captured with the servo. Constants only, like
    /// [`Self::set_pose`]; the device reads it after
    /// [`WgpuAbaSolver::upload_tether`] (or a full upload). Returns `false`
    /// (writing nothing) for an out-of-range link, a link that is not a
    /// floating root (the CPU tether has the same restriction) or a
    /// non-finite pose.
    // qual:test_helper
    pub fn set_tether_pose(&mut self, link: usize, position: Vec3, orientation: Quat) -> bool {
        if link >= self.link_count || !position.is_finite() || !orientation.is_finite() {
            return false;
        }
        let base = link * C_WORDS as usize;
        // The CPU tether exists only on a floating *root*: kind floating and
        // no parent joint frame (`FeatherstoneEngine` requires
        // `Floating && parent.is_none()`). A floating link below a parent
        // would stage a target the kernel never reads.
        if self.constants[base + C_KIND as usize] != KIND_FLOATING
            || self.constants[base + C_PARENT as usize] != NONE
        {
            return false;
        }
        for (lane, value) in [position.x, position.y, position.z].into_iter().enumerate() {
            record_f32(&mut self.constants, base, C_TETHER_P + lane as u32, value);
        }
        for (lane, value) in orientation.to_array().into_iter().enumerate() {
            record_f32(&mut self.constants, base, C_TETHER_Q + lane as u32, value);
        }
        true
    }

    /// Adds one world-frame contact impulse at `point` to chain link `link`
    /// (the GPU mirror of [`FeatherstoneEngine::apply_impulse`]): the kernel
    /// folds it into the next step's bias force as `impulse / dt` and
    /// consumes it, exactly like the CPU's one-shot `ext_impulses` channel
    /// (`docs/ragdoll-design.md` §8.5, §10.4). The linear part acts at the
    /// link's COM, the torque follows from `point`. Out-of-range links and
    /// non-finite inputs are ignored (never a NaN source downstream).
    ///
    /// The impulse is staged on the host record only: it reaches the device
    /// on the next [`WgpuAbaSolver::upload`] and is consumed by the first
    /// dispatch after it (the device chain keeps its own state between
    /// dispatches). The partial uploads ([`WgpuAbaSolver::upload_drive`],
    /// [`WgpuAbaSolver::upload_tether`]) never resend it; a full upload after
    /// the kernel consumed it would apply it twice, so refresh the record
    /// with [`WgpuAbaSolver::try_download`] and [`Self::set_state`] first.
    // qual:test_helper
    pub fn apply_impulse(&mut self, link: usize, point: Vec3, impulse: Vec3) {
        if link >= self.link_count || !point.is_finite() || !impulse.is_finite() {
            return;
        }
        let base = link * S_WORDS as usize;
        let lane = |at: u32| f32::from_bits(self.state[base + at as usize]);
        let center = Vec3::new(lane(S_POS), lane(S_POS + 1), lane(S_POS + 2));
        let torque = (point - center).cross(impulse);
        for (at, delta) in [(S_EXT_LIN, impulse), (S_EXT_ANG, torque)] {
            for (axis, value) in delta.to_array().iter().enumerate() {
                let word = base + at as usize + axis;
                let old = f32::from_bits(self.state[word]);
                self.state[word] = (old + *value).to_bits();
            }
        }
    }

    /// Replaces the state records with the words downloaded from the device
    /// ([`WgpuAbaSolver::try_download`]).
    ///
    /// # Panics
    /// When `words` is shorter than the staged link count's records.
    // qual:test_helper
    pub fn set_state(&mut self, words: &[u32]) {
        let needed = self.link_count * S_WORDS as usize;
        assert!(words.len() >= needed, "downloaded state is too short");
        self.state[..needed].copy_from_slice(&words[..needed]);
    }

    /// Stages a host teleport of link `link`'s body pose (position and
    /// orientation): the next dispatch's `resync_coordinates` re-derives the
    /// generalized coordinate from it, exactly like `get_body_mut` on the
    /// CPU engine. Velocities are untouched. Returns `false` (writing
    /// nothing) for an out-of-range link or a non-finite pose.
    // qual:test_helper
    pub fn set_body_pose(&mut self, link: usize, position: Vec3, orientation: Quat) -> bool {
        if link >= self.link_count || !position.is_finite() || !orientation.is_finite() {
            return false;
        }
        let base = link * S_WORDS as usize;
        for (lane, value) in [position.x, position.y, position.z].into_iter().enumerate() {
            record_f32(&mut self.state, base, S_POS + lane as u32, value);
        }
        for (lane, value) in orientation.to_array().into_iter().enumerate() {
            record_f32(&mut self.state, base, S_QUAT + lane as u32, value);
        }
        true
    }

    /// Writes the staged body and generalized-coordinate state back into
    /// `engine` (the download half of a device step).
    // qual:test_helper
    // qual:allow(complexity, magic_numbers) reason: "the quaternion lanes of the pose record"
    pub fn write_back(&self, engine: &mut FeatherstoneEngine) {
        let links = engine.links_view_mut();
        for (index, link) in links.iter_mut().enumerate() {
            let base = index * S_WORDS as usize;
            let lane = |at: u32| f32::from_bits(self.state[base + at as usize]);
            link.q = lane(S_Q);
            link.qd = lane(S_QD);
            link.body.position = Vec3::new(lane(S_POS), lane(S_POS + 1), lane(S_POS + 2));
            link.body.orientation = Quat::from_xyzw(
                lane(S_QUAT),
                lane(S_QUAT + 1),
                lane(S_QUAT + 2),
                lane(S_QUAT + 3),
            );
            link.body.velocity = Vec3::new(lane(S_LINVEL), lane(S_LINVEL + 1), lane(S_LINVEL + 2));
            link.body.angular_velocity =
                Vec3::new(lane(S_ANGVEL), lane(S_ANGVEL + 1), lane(S_ANGVEL + 2));
            link.body.torque = Vec3::new(lane(S_TORQUE), lane(S_TORQUE + 1), lane(S_TORQUE + 2));
            link.servo = read_servo(lane(S_SERVO) != 0.0, &lane);
        }
    }

    /// Words the scratch binding needs: one region per link plus the chain
    /// temporary block.
    // qual:test_helper
    pub fn scratch_words(&self) -> usize {
        self.link_count * L_WORDS as usize + T_WORDS as usize
    }
}

/// Reads a staged servo override back into a [`JointMotor`] (`None` when the
/// flag is clear or the numbers are not a valid motor).
///
/// The enum words are staged as raw `u32` (the kernel reads them as words),
/// so they are recovered with `to_bits`: reading them as float values would
/// truncate `Position`/`Servo` to `Velocity`.
fn read_servo(present: bool, lane: &dyn Fn(u32) -> f32) -> Option<JointMotor> {
    if !present {
        return None;
    }
    let kind = match f32::to_bits(lane(S_SERVO_KIND)) {
        0 => MotorKind::Velocity,
        2 => MotorKind::Servo,
        _ => MotorKind::Position,
    };
    let model = if f32::to_bits(lane(S_SERVO_MODEL)) == 0 {
        MotorModel::AccelerationBased
    } else {
        MotorModel::ForceBased
    };
    JointMotor::try_new(
        kind,
        lane(S_SERVO_POS),
        lane(S_SERVO_TVEL),
        lane(S_SERVO_STIFF),
        lane(S_SERVO_DAMP),
        lane(S_SERVO_MAX),
        model,
    )
}

/// Writes an `f32` word of a flat record.
fn record_f32(words: &mut [u32], base: usize, at: u32, value: f32) {
    words[base + at as usize] = value.to_bits();
}

/// Writes a `u32` word of a flat record.
fn record_u32(words: &mut [u32], base: usize, at: u32, value: u32) {
    words[base + at as usize] = value;
}

/// Writes one motor's numbers at `kind_at` (`C_SPEC_*` or `S_SERVO_*`).
// qual:allow(complexity, magic_numbers) reason: "the six motor lanes after the kind word"
fn stage_motor(words: &mut [u32], base: usize, kind_at: u32, motor: &JointMotor) {
    let kind = match motor.kind {
        MotorKind::Velocity => 0,
        MotorKind::Position => 1,
        MotorKind::Servo => 2,
    };
    let model = match motor.model {
        MotorModel::AccelerationBased => 0,
        MotorModel::ForceBased => 1,
    };
    record_u32(words, base, kind_at, kind);
    record_f32(words, base, kind_at + 1, motor.target_position);
    record_f32(words, base, kind_at + 2, motor.target_velocity);
    record_f32(words, base, kind_at + 3, motor.stiffness);
    record_f32(words, base, kind_at + 4, motor.damping);
    record_f32(words, base, kind_at + 5, motor.max_force);
    record_u32(words, base, kind_at + 6, model);
}

/// Default pose record lanes of one link: no output slot, no parent and a
/// unit parent scale until [`GpuAbaChain::set_pose`] binds the bone to its
/// skeleton slot.
fn stage_pose_defaults(constants: &mut [u32], index: usize) {
    let base = index * C_WORDS as usize;
    record_u32(constants, base, C_POSE_PARENT, NONE);
    record_f32(constants, base, C_POSE_SCALE, 1.0);
    record_f32(constants, base, C_POSE_SCALE + 1, 1.0);
    record_f32(constants, base, C_POSE_SCALE + 2, 1.0);
    record_u32(constants, base, C_POSE_SLOT, NONE);
}

/// Writes one link's constant record (`C_*`) and its drive binding.
// qual:allow(complexity, max_function_lines=89) reason: "one record: every field of the joint frame, the inertia and the drive is one write"
// qual:allow(complexity, magic_numbers) reason: "record-relative lane offsets (the C_* constants name the bases)"
fn stage_constant(constants: &mut [u32], index: usize, link: &Link, drive: &GpuDriveTick<'_>) {
    let base = index * C_WORDS as usize;
    record_u32(
        constants,
        base,
        C_PARENT,
        link.parent.map_or(NONE, |parent| parent as u32),
    );
    record_f32(constants, base, C_DAMPING, link.damping);
    record_f32(constants, base, C_FRICTION, link.friction);
    record_f32(constants, base, C_MASS, link.body.mass);
    record_f32(constants, base, C_INERTIA, link.body.inertia.x);
    record_f32(constants, base, C_INERTIA + 1, link.body.inertia.y);
    record_f32(constants, base, C_INERTIA + 2, link.body.inertia.z);
    record_f32(constants, base, C_TETHER_P, link.tether_pos.x);
    record_f32(constants, base, C_TETHER_P + 1, link.tether_pos.y);
    record_f32(constants, base, C_TETHER_P + 2, link.tether_pos.z);
    record_f32(constants, base, C_TETHER_Q, link.tether_quat.x);
    record_f32(constants, base, C_TETHER_Q + 1, link.tether_quat.y);
    record_f32(constants, base, C_TETHER_Q + 2, link.tether_quat.z);
    record_f32(constants, base, C_TETHER_Q + 3, link.tether_quat.w);
    if let Some(bone) = drive.bones.get(index) {
        record_f32(constants, base, C_DRIVE_AXIS, bone.axis.x);
        record_f32(constants, base, C_DRIVE_AXIS + 1, bone.axis.y);
        record_f32(constants, base, C_DRIVE_AXIS + 2, bone.axis.z);
        record_f32(constants, base, C_REST_R, bone.rest_rotation.x);
        record_f32(constants, base, C_REST_R + 1, bone.rest_rotation.y);
        record_f32(constants, base, C_REST_R + 2, bone.rest_rotation.z);
        record_f32(constants, base, C_REST_R + 3, bone.rest_rotation.w);
        record_f32(constants, base, C_DRIVE_STIFF, bone.stiffness);
        record_f32(constants, base, C_MOTOR_DAMP, bone.damping);
        record_f32(constants, base, C_MOTOR_MAX, bone.max_torque);
    }
    match link.joint {
        LinkJoint::Floating => record_u32(constants, base, C_KIND, KIND_FLOATING),
        LinkJoint::Fixed { rel_pos, rel_quat } => {
            record_u32(constants, base, C_KIND, KIND_FIXED);
            record_f32(constants, base, C_REL_P, rel_pos.x);
            record_f32(constants, base, C_REL_P + 1, rel_pos.y);
            record_f32(constants, base, C_REL_P + 2, rel_pos.z);
            record_f32(constants, base, C_REL_Q, rel_quat.x);
            record_f32(constants, base, C_REL_Q + 1, rel_quat.y);
            record_f32(constants, base, C_REL_Q + 2, rel_quat.z);
            record_f32(constants, base, C_REL_Q + 3, rel_quat.w);
        }
        LinkJoint::Revolute {
            axis,
            q_off,
            r_pj,
            s0,
            s_ang,
            s_lin,
            ref_angle,
            limit,
            spec_motor,
        } => {
            record_u32(constants, base, C_KIND, KIND_REVOLUTE);
            record_f32(constants, base, C_AXIS, axis.x);
            record_f32(constants, base, C_AXIS + 1, axis.y);
            record_f32(constants, base, C_AXIS + 2, axis.z);
            record_f32(constants, base, C_QOFF, q_off.x);
            record_f32(constants, base, C_QOFF + 1, q_off.y);
            record_f32(constants, base, C_QOFF + 2, q_off.z);
            record_f32(constants, base, C_QOFF + 3, q_off.w);
            record_f32(constants, base, C_RPJ, r_pj.x);
            record_f32(constants, base, C_RPJ + 1, r_pj.y);
            record_f32(constants, base, C_RPJ + 2, r_pj.z);
            record_f32(constants, base, C_S0, s0.x);
            record_f32(constants, base, C_S0 + 1, s0.y);
            record_f32(constants, base, C_S0 + 2, s0.z);
            record_f32(constants, base, C_SANG, s_ang.x);
            record_f32(constants, base, C_SANG + 1, s_ang.y);
            record_f32(constants, base, C_SANG + 2, s_ang.z);
            record_f32(constants, base, C_LINEAR, s_lin.x);
            record_f32(constants, base, C_LINEAR + 1, s_lin.y);
            record_f32(constants, base, C_LINEAR + 2, s_lin.z);
            record_f32(constants, base, C_REF, ref_angle);
            if let Some(window) = limit {
                record_u32(constants, base, C_LIMIT, 1);
                record_f32(constants, base, C_LIM_LO, window.min);
                record_f32(constants, base, C_LIM_HI, window.max);
            }
            if let Some(motor) = spec_motor {
                record_u32(constants, base, C_SPEC, 1);
                stage_motor(constants, base, C_SPEC_KIND, &motor);
            }
        }
    }
}

/// Writes one link's live state record (`S_*`) plus its drive inputs.
// qual:allow(complexity, magic_numbers) reason: "record-relative lane offsets (the S_* constants name the bases)"
fn stage_state(state: &mut [u32], index: usize, link: &Link, drive: &GpuDriveTick<'_>) {
    let base = index * S_WORDS as usize;
    record_f32(state, base, S_Q, link.q);
    record_f32(state, base, S_QD, link.qd);
    record_f32(state, base, S_POS, link.body.position.x);
    record_f32(state, base, S_POS + 1, link.body.position.y);
    record_f32(state, base, S_POS + 2, link.body.position.z);
    record_f32(state, base, S_QUAT, link.body.orientation.x);
    record_f32(state, base, S_QUAT + 1, link.body.orientation.y);
    record_f32(state, base, S_QUAT + 2, link.body.orientation.z);
    record_f32(state, base, S_QUAT + 3, link.body.orientation.w);
    record_f32(state, base, S_LINVEL, link.body.velocity.x);
    record_f32(state, base, S_LINVEL + 1, link.body.velocity.y);
    record_f32(state, base, S_LINVEL + 2, link.body.velocity.z);
    record_f32(state, base, S_ANGVEL, link.body.angular_velocity.x);
    record_f32(state, base, S_ANGVEL + 1, link.body.angular_velocity.y);
    record_f32(state, base, S_ANGVEL + 2, link.body.angular_velocity.z);
    record_f32(state, base, S_TORQUE, link.body.torque.x);
    record_f32(state, base, S_TORQUE + 1, link.body.torque.y);
    record_f32(state, base, S_TORQUE + 2, link.body.torque.z);
    if let Some(motor) = &link.servo {
        record_u32(state, base, S_SERVO, 1);
        stage_motor(state, base, S_SERVO_KIND, motor);
    }
    let anim = drive
        .anim_rotations
        .get(index)
        .copied()
        .unwrap_or(Quat::IDENTITY);
    record_f32(state, base, S_ANIM, anim.x);
    record_f32(state, base, S_ANIM + 1, anim.y);
    record_f32(state, base, S_ANIM + 2, anim.z);
    record_f32(state, base, S_ANIM + 3, anim.w);
    record_f32(
        state,
        base,
        S_WEIGHT,
        drive.weights.get(index).copied().unwrap_or(0.0),
    );
}

/// Smallest allocated element capacity of the chain buffers.
const MIN_LINKS: usize = 4;

/// Storage buffers the chain kernel binds in one compute stage (params,
/// constants, state, scratch and pose): the device must expose at least this
/// many (`wgpu::Limits::downlevel_defaults` allows four).
pub const REQUIRED_STORAGE_BUFFERS: u32 = 5;

/// Device solver over `cs_main_chain`: stages one chain, dispatches the ABA
/// step and (opt-in) downloads the state.
///
/// The chain stays on the device between steps; [`Self::step`] is the frame
/// path and [`Self::try_download`] is the test/tooling readback. The pose
/// output stays device-resident too: [`Self::pose_buffer`] hands it to a
/// consumer and [`Self::record_pose_copy`] copies it GPU→GPU
/// ([`Self::try_download_pose`] is the test/tooling readback).
///
/// The kernel binds [`REQUIRED_STORAGE_BUFFERS`] storage buffers in one
/// compute stage, one more than `downlevel_defaults`: the device passed to
/// the constructors must raise
/// `max_storage_buffers_per_shader_stage` accordingly.
pub struct WgpuAbaSolver {
    device: std::sync::Arc<wgpu::Device>,
    queue: std::sync::Arc<wgpu::Queue>,
    pipeline: wgpu::ComputePipeline,
    bind_group: wgpu::BindGroup,
    params_buf: wgpu::Buffer,
    constants_buf: wgpu::Buffer,
    state_buf: wgpu::Buffer,
    readback_state: wgpu::Buffer,
    pose_buf: wgpu::Buffer,
    readback_pose: wgpu::Buffer,
    /// Largest chain the chain buffers hold (params, constants, state,
    /// scratch and the state readback).
    pub max_links: usize,
    /// Largest pose output (joints) the pose buffers hold; `0` disables the
    /// pose write (`P_POSE_JOINTS` stays `0`). The pose buffer still holds one
    /// record then: wgpu rejects empty buffers.
    pub max_pose_joints: usize,
}

impl WgpuAbaSolver {
    /// Creates the solver on the given wgpu context with the pose capacity
    /// equal to `max_links` (see [`Self::new_with_pose`]).
    ///
    /// # Panics
    /// When the device exposes fewer than [`REQUIRED_STORAGE_BUFFERS`]
    /// storage buffers per compute stage.
    pub fn new(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        max_links: usize,
    ) -> Self {
        Self::new_with_pose(device, queue, max_links, max_links)
    }

    /// Creates the solver with an explicit pose-output capacity: `max_links`
    /// bounds the chain records, `max_pose_joints` the joint records of the
    /// pose output (the IK pass record region; `0` disables the pose write,
    /// the buffer still holds one record).
    ///
    /// # Panics
    /// When the device exposes fewer than [`REQUIRED_STORAGE_BUFFERS`]
    /// storage buffers per compute stage (the kernel binds five bindings in
    /// one stage). Capacities themselves are clamped to at least one element.
    // qual:allow(complexity, max_function_lines=140) reason: "pipeline, bind group and the six chain buffers: one device object's construction"
    // qual:allow(dry, boilerplate) reason: "the wgpu descriptor constructors are the API's shape, not copy-paste"
    // qual:allow(complexity, magic_numbers) reason: "word and byte strides of the record layout"
    pub fn new_with_pose(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        max_links: usize,
        max_pose_joints: usize,
    ) -> Self {
        let storage_buffers = device.limits().max_storage_buffers_per_shader_stage;
        assert!(
            storage_buffers >= REQUIRED_STORAGE_BUFFERS,
            "the ABA chain kernel binds {REQUIRED_STORAGE_BUFFERS} storage buffers per stage, \
             the device exposes {storage_buffers}"
        );
        let source = aba_chain_wgsl();
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("physics_aba_chain"),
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
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("physics_aba_chain_bgl"),
            entries: &[
                storage(ABA_PARAMS, true),
                storage(ABA_CONSTANTS, true),
                storage(ABA_STATE, false),
                storage(ABA_SCRATCH, false),
                storage(ABA_POSE, false),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("physics_aba_chain_layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("physics_aba_chain_pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(ABA_CHAIN_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        let cap = max_links.max(1).next_power_of_two().max(MIN_LINKS);
        let storage_buf = |label: &str, size: u64, extra: wgpu::BufferUsages| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST
                    | extra,
                mapped_at_creation: false,
            })
        };
        let params_buf = storage_buf(
            "physics_aba_params",
            ((PARAM_WORDS + cap) * 4) as u64,
            wgpu::BufferUsages::empty(),
        );
        let constants_buf = storage_buf(
            "physics_aba_constants",
            (cap * C_WORDS as usize * 4) as u64,
            wgpu::BufferUsages::empty(),
        );
        let state_buf = storage_buf(
            "physics_aba_state",
            (cap * S_WORDS as usize * 4) as u64,
            wgpu::BufferUsages::empty(),
        );
        let scratch_buf = storage_buf(
            "physics_aba_scratch",
            (cap * L_WORDS as usize * 4 + T_WORDS as usize * 4) as u64,
            wgpu::BufferUsages::empty(),
        );
        let readback_state = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_aba_state_readback"),
            size: (cap * S_WORDS as usize * 4) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pose_cap = max_pose_joints.max(1);
        let pose_buf = storage_buf(
            "physics_aba_pose",
            (pose_cap * POSE_WORDS as usize * 4) as u64,
            wgpu::BufferUsages::empty(),
        );
        let readback_pose = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_aba_pose_readback"),
            size: (pose_cap * POSE_WORDS as usize * 4) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("physics_aba_chain_bind"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: ABA_PARAMS,
                    resource: params_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: ABA_CONSTANTS,
                    resource: constants_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: ABA_STATE,
                    resource: state_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: ABA_SCRATCH,
                    resource: scratch_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: ABA_POSE,
                    resource: pose_buf.as_entire_binding(),
                },
            ],
        });
        Self {
            device,
            queue,
            pipeline,
            bind_group,
            params_buf,
            constants_buf,
            state_buf,
            readback_state,
            pose_buf,
            readback_pose,
            max_links,
            max_pose_joints,
        }
    }

    /// Uploads one chain (parameters, constants, state, order). The chain
    /// must fit `max_links`; the kernel reads only the `link_count` staged
    /// records, so the buffer tail is never read and is not zeroed.
    ///
    /// This writes the whole state record, so after device steps the host
    /// words are stale: refresh them with [`Self::try_download`] and
    /// [`GpuAbaChain::set_state`] before uploading again. Drive inputs and
    /// tether targets have partial uploads ([`Self::upload_drive`],
    /// [`Self::upload_tether`]) that leave the device state untouched.
    ///
    /// # Panics
    /// When the chain exceeds [`Self::max_links`], a record misses its word
    /// stride, the order names a link outside the chain, or the staged pose
    /// count exceeds [`Self::max_pose_joints`].
    // qual:test_helper
    pub fn upload(&self, chain: &GpuAbaChain) {
        self.assert_chain_fits(chain);
        let mut params = chain.params.clone();
        let order_base = params[P_ORDER as usize] as usize;
        if params.len() < order_base + chain.order.len() {
            params.resize(order_base + chain.order.len(), 0);
        }
        params[order_base..order_base + chain.order.len()].copy_from_slice(&chain.order);
        self.queue
            .write_buffer(&self.params_buf, 0, bytemuck::cast_slice(&params));
        self.queue.write_buffer(
            &self.constants_buf,
            0,
            bytemuck::cast_slice(&chain.constants),
        );
        self.queue
            .write_buffer(&self.state_buf, 0, bytemuck::cast_slice(&chain.state));
    }

    /// Copies skeleton-joint `anim_rotations` from a GPU sample buffer into
    /// this chain's `S_ANIM` lanes. `joint_of[link]` is the skeleton joint of
    /// that link; `joint_offset` is the root's first joint in `source`.
    ///
    /// The copy stays on the device: the host never reads the sample pose
    /// back and never uploads those quaternions.
    ///
    /// # Panics
    /// When `joint_of` is longer than [`Self::max_links`].
    pub fn copy_anim_from(&self, source: &wgpu::Buffer, joint_offset: u32, joint_of: &[usize]) {
        assert!(
            joint_of.len() <= self.max_links,
            "anim copy exceeds max_links"
        );
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_aba_anim_copy"),
            });
        for (link, joint) in joint_of.iter().enumerate() {
            let src = (u64::from(joint_offset) + *joint as u64) * ANIM_QUAT_WORDS * WORD_BYTES;
            let dst = (link as u64 * u64::from(S_WORDS) + u64::from(S_ANIM)) * WORD_BYTES;
            encoder.copy_buffer_to_buffer(
                source,
                src,
                &self.state_buf,
                dst,
                ANIM_QUAT_WORDS * WORD_BYTES,
            );
        }
        self.queue.submit([encoder.finish()]);
    }

    /// Uploads only the per-tick blend weights (`S_WEIGHT`), leaving
    /// `S_ANIM` and the simulated chain state on the device untouched.
    ///
    /// # Panics
    /// When the chain exceeds [`Self::max_links`] or its state records miss
    /// their word stride.
    pub fn upload_drive_weights(&self, chain: &GpuAbaChain) {
        Self::assert_state_records(chain, self.max_links);
        self.write_record_lanes(&self.state_buf, &chain.state, S_WORDS, WEIGHT_LANES);
    }

    /// Uploads only the per-tick drive lanes (`S_ANIM` rotation and
    /// `S_WEIGHT` of every link), leaving the simulated chain state on the
    /// device untouched: the no-readback counterpart of [`Self::upload`] for
    /// a host that stages [`GpuAbaChain::set_drive`] every tick.
    ///
    /// # Panics
    /// When the chain exceeds [`Self::max_links`] or its state records miss
    /// their word stride.
    pub fn upload_drive(&self, chain: &GpuAbaChain) {
        Self::assert_state_records(chain, self.max_links);
        self.write_record_lanes(&self.state_buf, &chain.state, S_WORDS, DRIVE_LANES);
    }

    /// Uploads the staged one-shot contact impulses (`S_EXT_ANG`/`S_EXT_LIN`)
    /// and clears them from `chain`: the kernel consumes them on the first
    /// dispatch after the upload, so keeping them staged would apply them
    /// twice on the next full [`Self::upload`]. The rest of the device state
    /// is untouched.
    ///
    /// A full [`Self::upload`] before that dispatch overwrites the state
    /// buffer with the cleared host record and the not-yet-consumed impulse
    /// is lost (the device state it would have joined is replaced too).
    ///
    /// # Panics
    /// When the chain exceeds [`Self::max_links`] or its state records miss
    /// their word stride.
    // qual:test_helper
    pub fn upload_impulses(&self, chain: &mut GpuAbaChain) {
        Self::assert_state_records(chain, self.max_links);
        self.write_record_lanes(&self.state_buf, &chain.state, S_WORDS, IMPULSE_LANES);
        clear_impulse_lanes(&mut chain.state);
    }

    /// Uploads only the staged tether targets (`C_TETHER_P`/`C_TETHER_Q`),
    /// leaving the simulated chain state and every other constant on the
    /// device untouched: the no-readback counterpart of [`Self::upload`] for
    /// a host that moves the tether with [`GpuAbaChain::set_tether_pose`].
    /// Only a floating root reads the lanes; a hinge record stages them
    /// unused.
    ///
    /// # Panics
    /// When the chain exceeds [`Self::max_links`] or its constant records
    /// miss their word stride.
    // qual:test_helper
    pub fn upload_tether(&self, chain: &GpuAbaChain) {
        Self::assert_constant_records(chain, self.max_links);
        self.write_record_lanes(&self.constants_buf, &chain.constants, C_WORDS, TETHER_LANES);
    }

    /// Writes one lane range of every record in `words` (record stride
    /// `stride`) to `buffer` at the same word offsets: the partial upload
    /// behind the drive, impulse and tether paths, which must not rewrite
    /// the device-owned state around them. Callers check the record count.
    fn write_record_lanes(
        &self,
        buffer: &wgpu::Buffer,
        words: &[u32],
        stride: u32,
        lanes: std::ops::Range<u32>,
    ) {
        for (index, record) in words.chunks_exact(stride as usize).enumerate() {
            let base = index * stride as usize;
            self.queue.write_buffer(
                buffer,
                (base + lanes.start as usize) as u64 * WORD_BYTES,
                bytemuck::cast_slice(&record[lanes.start as usize..lanes.end as usize]),
            );
        }
    }

    /// `chain` must fit the chain buffers: every upload and the dispatch
    /// index at most `max_links` records.
    fn assert_link_count(chain: &GpuAbaChain, max_links: usize) {
        assert!(
            chain.link_count <= max_links,
            "staged {} links exceed max_links {}",
            chain.link_count,
            max_links
        );
    }

    /// `chain`'s state record must hold one full record per link.
    fn assert_state_records(chain: &GpuAbaChain, max_links: usize) {
        Self::assert_link_count(chain, max_links);
        assert_eq!(chain.state.len(), chain.link_count * S_WORDS as usize);
    }

    /// `chain`'s constant record must hold one full record per link.
    fn assert_constant_records(chain: &GpuAbaChain, max_links: usize) {
        Self::assert_link_count(chain, max_links);
        assert_eq!(chain.constants.len(), chain.link_count * C_WORDS as usize);
    }

    /// Full-chain checks of [`Self::upload`]: the chain size, both record
    /// strides, the outward order and the pose capacity. `P_POSE_JOINTS`
    /// beyond [`Self::max_pose_joints`] would overrun the pose buffer (and
    /// leave stale live weights in its tail), so the upload refuses it.
    fn assert_chain_fits(&self, chain: &GpuAbaChain) {
        Self::assert_link_count(chain, self.max_links);
        assert_eq!(chain.constants.len(), chain.link_count * C_WORDS as usize);
        assert_eq!(chain.state.len(), chain.link_count * S_WORDS as usize);
        assert!(
            chain
                .order
                .iter()
                .all(|entry| (*entry as usize) < chain.link_count),
            "order names a link outside the staged chain"
        );
        let pose_joints = chain.params[P_POSE_JOINTS as usize] as usize;
        assert!(
            pose_joints <= self.max_pose_joints,
            "staged pose of {pose_joints} joints exceeds max_pose_joints {}",
            self.max_pose_joints
        );
    }

    /// Writes the tick length into the params record and records the chain
    /// dispatch into `encoder` without submitting or waiting: the frame path
    /// can enqueue the fixed tick next to its other GPU work and consume the
    /// state buffer on the device, while [`Self::step`] keeps the
    /// submit-and-wait form for tests and host code.
    ///
    /// The staged state (chain words, impulses, drive inputs) must have been
    /// uploaded before the submit (fully or through the partial uploads), and
    /// the pose capacity was checked there. `dt` is one value per submit: the
    /// write lands on the queue ahead of the encoded passes, so every
    /// dispatch recorded into the same submission reads the last `dt` written
    /// before it was submitted.
    ///
    /// # Panics
    /// On a non-finite or non-positive `dt` (the CPU step is a no-op there;
    /// the caller checks first).
    // qual:test_helper
    pub fn record(&self, encoder: &mut wgpu::CommandEncoder, dt: f32) {
        assert!(
            dt.is_finite() && dt > 0.0,
            "chain step needs a finite positive dt"
        );
        self.queue.write_buffer(
            &self.params_buf,
            u64::from(P_DT) * WORD_BYTES,
            bytemuck::cast_slice(&[dt]),
        );
        let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("physics_aba_chain_pass"),
            timestamp_writes: None,
        });
        cpass.set_pipeline(&self.pipeline);
        cpass.set_bind_group(0, &self.bind_group, &[]);
        cpass.dispatch_workgroups(1, 1, 1);
    }

    /// Records one fixed chain step of `dt` and submits it without waiting:
    /// queue order makes every later submission (the frame's IK pass and its
    /// pose hand-off) observe the step, while the host never blocks on it.
    /// Like [`Self::record`], it steps the uploaded chain: stage host changes
    /// (state, drive, impulses) with the partial uploads first.
    ///
    /// # Panics
    /// On a non-finite or non-positive `dt` (the CPU step is a no-op there;
    /// the caller checks first).
    pub fn submit(&self, dt: f32) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_aba_chain_submit"),
            });
        self.record(&mut encoder, dt);
        self.queue.submit([encoder.finish()]);
    }

    /// Dispatches one fixed chain step of `dt` and waits for it. The state
    /// buffer is updated in place; nothing is read back. Like
    /// [`Self::record`], it steps the uploaded chain: stage host changes
    /// (state, drive, impulses) with [`Self::upload`] first.
    ///
    /// # Panics
    /// On a non-finite or non-positive `dt` (the CPU step is a no-op there;
    /// the caller checks first).
    // qual:test_helper
    pub fn step(&self, dt: f32) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_aba_chain_step"),
            });
        self.record(&mut encoder, dt);
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
    }

    /// Copies the first `links` state records back and returns them as
    /// words (the [`GpuAbaChain::state`] layout).
    ///
    /// # Panics
    /// When `links` exceeds [`Self::max_links`].
    ///
    /// # Errors
    /// [`GpuDispatchError`] when the copy, mapping or mapped range fails.
    // qual:test_helper
    pub fn try_download(&self, links: usize) -> Result<Vec<u32>, GpuDispatchError> {
        assert!(links <= self.max_links, "download exceeds max_links");
        let size = (links * S_WORDS as usize) as u64 * WORD_BYTES;
        read_back(
            &self.device,
            &self.queue,
            &self.state_buf,
            &self.readback_state,
            size,
        )
    }

    /// The device pose-output buffer (`POSE_WORDS` per joint): the GPU→GPU
    /// source of the IK pass's ragdoll records. A consumer either binds it
    /// directly or copies it with [`Self::record_pose_copy`]; the frame path
    /// never reads it back ([`Self::try_download_pose`] is the test/tooling
    /// readback). The records are those of the last dispatch: a chain that
    /// stops stepping (mode `Animated`) leaves its last pose weights behind,
    /// so a consumer either dispatches every tick it reads them or zeroes the
    /// weight lane on the mode change.
    pub fn pose_buffer(&self) -> &wgpu::Buffer {
        &self.pose_buf
    }

    /// Records a GPU→GPU copy of the first `joints` pose records into `dst`
    /// at byte offset `dst_offset` (the ragdoll region of the IK pass's
    /// side-data buffer): the pose never leaves the device. The copy is
    /// ordered inside `encoder`, so it sees the chain steps recorded before
    /// it.
    ///
    /// `dst` must be a buffer with `COPY_DST` (a storage buffer of the
    /// consumer pass qualifies) and `dst_offset` must be 4-byte aligned, the
    /// wgpu copy alignment.
    ///
    /// # Panics
    /// When `joints` exceeds [`Self::max_pose_joints`], `dst_offset` is not
    /// 4-byte aligned, or the copy does not fit `dst`.
    // qual:test_helper
    pub fn record_pose_copy(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        dst: &wgpu::Buffer,
        dst_offset: u64,
        joints: usize,
    ) {
        assert!(
            joints <= self.max_pose_joints,
            "pose copy exceeds max_pose_joints"
        );
        assert!(
            dst_offset.is_multiple_of(WORD_BYTES),
            "pose copy offset must be 4-byte aligned"
        );
        let size = (joints * POSE_WORDS as usize) as u64 * WORD_BYTES;
        // `checked_add`: a wrapping sum would let an oversized offset pass
        // the capacity assert and record an out-of-bounds copy.
        assert!(
            dst_offset
                .checked_add(size)
                .is_some_and(|end| end <= dst.size()),
            "pose copy does not fit the destination buffer"
        );
        encoder.copy_buffer_to_buffer(&self.pose_buf, 0, dst, dst_offset, size);
    }

    /// Copies the first `joints` pose records back and returns them as words
    /// (the `POSE_WORDS` layout: translation `vec4`, rotation `vec4`, weight
    /// `vec4`). Test/tooling readback, never the frame path; `joints = 0`
    /// (all a zero [`Self::max_pose_joints`] allows) returns an empty
    /// vector.
    ///
    /// # Panics
    /// When `joints` exceeds [`Self::max_pose_joints`].
    ///
    /// # Errors
    /// [`GpuDispatchError`] when the copy, mapping or mapped range fails.
    // qual:test_helper
    pub fn try_download_pose(&self, joints: usize) -> Result<Vec<u32>, GpuDispatchError> {
        assert!(
            joints <= self.max_pose_joints,
            "download exceeds max_pose_joints"
        );
        let size = (joints * POSE_WORDS as usize) as u64 * WORD_BYTES;
        read_back(
            &self.device,
            &self.queue,
            &self.pose_buf,
            &self.readback_pose,
            size,
        )
    }
}

/// Zeroes the consumed one-shot impulse lanes of every state record
/// (`S_EXT_ANG..S_WORDS`), so a later full upload does not apply them again.
fn clear_impulse_lanes(state: &mut [u32]) {
    for record in state.chunks_exact_mut(S_WORDS as usize) {
        for at in S_EXT_ANG..S_WORDS {
            record[at as usize] = 0;
        }
    }
}

/// Copies `size` bytes of `source` into `readback` on the device, waits and
/// returns the mapped words. The readback buffer must be `MAP_READ` and at
/// least `size` bytes; the caller sizes both.
fn read_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    source: &wgpu::Buffer,
    readback: &wgpu::Buffer,
    size: u64,
) -> Result<Vec<u32>, GpuDispatchError> {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("physics_aba_download"),
    });
    encoder.copy_buffer_to_buffer(source, 0, readback, 0, size);
    queue.submit([encoder.finish()]);
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .ok();
    let slice = readback.slice(..size);
    super::await_map(device, &slice)?;
    let mapped = slice.get_mapped_range()?;
    let words: Vec<u32> = bytemuck::cast_slice(&mapped).to_vec();
    drop(mapped);
    readback.unmap();
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::articulated::BaseJoint;
    use crate::body::RigidBody;
    use crate::engine::PhysicsEngine;
    use crate::joint::JointKind;

    /// Two-link chain with one driven hinge, root floating.
    fn chain() -> (
        FeatherstoneEngine,
        crate::body::BodyHandle,
        crate::joint::JointHandle,
    ) {
        let mut engine = FeatherstoneEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let root = engine.add_root(
            RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.2), 2.0),
            BaseJoint::Floating,
        );
        let child = engine.add_body(RigidBody::new_box(
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.1, 0.3, 0.1),
            1.0,
        ));
        let hinge = engine
            .add_joint(
                root,
                child,
                JointKind::Revolute {
                    local_anchor_a: Vec3::new(0.0, -1.0, 0.0),
                    local_anchor_b: Vec3::ZERO,
                    local_axis_a: Vec3::Z,
                    local_axis_b: Vec3::Z,
                    limit: None,
                    motor: None,
                },
            )
            .expect("revolute hinge admits");
        engine.set_joint_damping(hinge, 0.5);
        engine.set_joint_friction(hinge, 0.2);
        (engine, child, hinge)
    }

    /// The staged words are exactly the engine's state: capture then
    /// write-back restores pose, coordinates, velocities and the servo
    /// bit for bit (no device needed).
    #[test]
    fn capture_round_trips_the_engine_state() {
        let (mut engine, child, hinge) = chain();
        {
            let body = engine.get_body_mut(child).expect("child body");
            body.position += Vec3::new(0.1, 0.2, 0.3);
            body.orientation = Quat::from_rotation_z(0.3) * body.orientation;
            body.velocity = Vec3::new(0.4, -0.2, 0.1);
            body.angular_velocity = Vec3::new(0.1, 0.2, -0.3);
        }
        engine
            .set_joint_motor(hinge, JointMotor::position(0.25, 100.0, 2.0, 20.0))
            .expect("servo on a hinge");
        let bones = [
            GpuDriveBone::default(),
            GpuDriveBone {
                rest_rotation: Quat::from_rotation_x(0.2),
                axis: Vec3::Z,
                stiffness: 100.0,
                damping: 2.0,
                max_torque: 20.0,
            },
        ];
        let anim = [Quat::IDENTITY, Quat::from_rotation_z(0.4)];
        let weights = [1.0, 0.5];
        let staged = GpuAbaChain::capture(
            &engine,
            &GpuDriveTick {
                anim_rotations: &anim,
                weights: &weights,
                bones: &bones,
            },
        );
        assert_eq!(staged.link_count, 2);
        assert_eq!(staged.constants.len(), 2 * C_WORDS as usize);
        assert_eq!(staged.state.len(), 2 * S_WORDS as usize);
        assert_eq!(
            staged.scratch_words(),
            2 * L_WORDS as usize + T_WORDS as usize
        );
        assert_eq!(staged.order, vec![0, 1]);
        let mut copy = engine.clone();
        copy.get_body_mut(child).expect("copy body").position = Vec3::ZERO;
        copy.set_joint_motor(hinge, None)
            .expect("clear the copy's servo");
        staged.write_back(&mut copy);
        let want = engine.get_body(child).expect("engine body");
        let got = copy.get_body(child).expect("copy body");
        assert_eq!(got.position, want.position);
        assert_eq!(got.orientation, want.orientation);
        assert_eq!(got.velocity, want.velocity);
        assert_eq!(got.angular_velocity, want.angular_velocity);
        assert_eq!(copy.joint_angle(hinge), engine.joint_angle(hinge));
        assert_eq!(copy.joint_velocity(hinge), engine.joint_velocity(hinge));
        let servo = copy.joint_motor(hinge).expect("servo restored");
        assert_eq!(servo.target_position, 0.25);
        assert_eq!(servo.stiffness, 100.0);
        // The enum words are raw `u32`: a float round-trip used to turn
        // Position into Velocity here.
        assert_eq!(servo.kind, MotorKind::Position);
        assert_eq!(servo.model, MotorModel::AccelerationBased);
    }

    /// `f32` lane `at` of the state record starting at `base`.
    fn lane(chain: &GpuAbaChain, base: usize, at: u32) -> f32 {
        f32::from_bits(chain.state[base + at as usize])
    }

    /// Word `at` of constant record `link`.
    fn constant(chain: &GpuAbaChain, link: usize, at: u32) -> u32 {
        chain.constants[link * C_WORDS as usize + at as usize]
    }

    /// A world impulse stages as its linear lanes plus the torque about the
    /// link COM, accumulates like the CPU's one-shot list, and rejects
    /// non-finite input and out-of-range links.
    #[test]
    fn apply_impulse_stages_world_impulse() {
        let (engine, child, _) = chain();
        let mut staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        let center = engine.get_body(child).expect("child body").position;
        let point = center + Vec3::X;
        let impulse = Vec3::new(0.0, 2.0, 0.0);
        let base = child.index() * S_WORDS as usize;
        staged.apply_impulse(child.index(), point, impulse);
        staged.apply_impulse(child.index(), point, impulse);
        assert_eq!(lane(&staged, base, S_EXT_LIN), 0.0);
        assert_eq!(lane(&staged, base, S_EXT_LIN + 1), 2.0 * 2.0);
        assert_eq!(lane(&staged, base, S_EXT_LIN + 2), 0.0);
        // (point - center) × impulse = +Z·2.0, twice.
        assert_eq!(lane(&staged, base, S_EXT_ANG + 2), 2.0 * 2.0);
        // At the COM the impulse has no lever arm: the torque stays zero.
        staged.apply_impulse(child.index(), center, impulse);
        assert_eq!(lane(&staged, base, S_EXT_ANG), 0.0);
        assert_eq!(lane(&staged, base, S_EXT_ANG + 1), 0.0);
        assert_eq!(lane(&staged, base, S_EXT_ANG + 2), 2.0 * 2.0);
        assert_eq!(lane(&staged, base, S_EXT_LIN + 1), 3.0 * 2.0);
        // Another point turns the same impulse into a different torque.
        staged.apply_impulse(child.index(), center + Vec3::Y, impulse);
        assert_eq!(lane(&staged, base, S_EXT_ANG), 0.0);
        assert_eq!(lane(&staged, base, S_EXT_ANG + 1), 0.0);
        assert_eq!(lane(&staged, base, S_EXT_ANG + 2), 2.0 * 2.0);
        staged.apply_impulse(child.index(), center + Vec3::Z, impulse);
        // Z × Y = −X.
        assert_eq!(lane(&staged, base, S_EXT_ANG), -2.0);
        assert_eq!(lane(&staged, base, S_EXT_ANG + 1), 0.0);
        assert_eq!(lane(&staged, base, S_EXT_ANG + 2), 2.0 * 2.0);
        // Non-finite impulse (and point) and out-of-range links write nothing.
        let before: Vec<u32> = staged.state.clone();
        staged.apply_impulse(child.index(), point, Vec3::NAN);
        staged.apply_impulse(child.index(), Vec3::INFINITY, impulse);
        staged.apply_impulse(staged.link_count + 1, point, impulse);
        assert_eq!(staged.state, before);
    }

    /// A zero-budget servo round-trips through the state record: the budget
    /// is a real number, not a presence flag, so `write_back` restores it.
    #[test]
    fn zero_budget_servo_round_trips() {
        let (mut engine, _, hinge) = chain();
        let motor = JointMotor::position(0.1, 50.0, 1.0, 0.0);
        engine
            .set_joint_motor(hinge, motor)
            .expect("servo on a hinge");
        let staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        let mut copy = engine.clone();
        copy.set_joint_motor(hinge, None).expect("clear the copy");
        staged.write_back(&mut copy);
        let restored = copy.joint_motor(hinge).expect("servo restored");
        assert_eq!(restored.max_force, 0.0);
        assert_eq!(restored.stiffness, 50.0);
    }

    /// The pose binding stages into the constant records at the documented
    /// lanes; links without a binding keep the inert defaults, and an empty
    /// input disables the output again.
    #[test]
    fn set_pose_stages_the_skeleton_binding() {
        let (engine, _, _) = chain();
        let mut staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        let bindings = [
            GpuPoseBinding {
                joint: 0,
                parent: None,
                parent_scale: Vec3::ONE,
            },
            GpuPoseBinding {
                joint: 2,
                parent: Some(0),
                parent_scale: Vec3::splat(0.5),
            },
        ];
        staged.set_pose(&GpuPoseInput {
            bindings: &bindings,
            joints: 4,
        });
        assert_eq!(staged.params[P_POSE_JOINTS as usize], 4);
        assert_eq!(constant(&staged, 0, C_POSE_SLOT), 0);
        assert_eq!(constant(&staged, 0, C_POSE_PARENT), NONE);
        assert_eq!(f32::from_bits(constant(&staged, 0, C_POSE_SCALE)), 1.0);
        assert_eq!(constant(&staged, 1, C_POSE_SLOT), 2);
        assert_eq!(constant(&staged, 1, C_POSE_PARENT), 0);
        assert_eq!(f32::from_bits(constant(&staged, 1, C_POSE_SCALE + 1)), 0.5);
        // Unlisted links keep the inert defaults.
        staged.set_pose(&GpuPoseInput {
            bindings: &bindings[..1],
            joints: 4,
        });
        assert_eq!(constant(&staged, 1, C_POSE_SLOT), NONE);
        assert_eq!(constant(&staged, 1, C_POSE_PARENT), NONE);
        staged.set_pose(&GpuPoseInput::default());
        assert_eq!(staged.params[P_POSE_JOINTS as usize], 0);
        assert_eq!(constant(&staged, 0, C_POSE_SLOT), NONE);
    }

    /// A host teleport stages the body pose lanes; out-of-range links and
    /// non-finite poses are refused without a write.
    #[test]
    fn set_body_pose_stages_a_teleport() {
        let (engine, child, _) = chain();
        let mut staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        let position = Vec3::new(1.0, 2.0, 3.0);
        let orientation = Quat::from_rotation_x(0.4);
        assert!(staged.set_body_pose(child.index(), position, orientation));
        let base = child.index() * S_WORDS as usize;
        assert_eq!(
            Vec3::new(
                lane(&staged, base, S_POS),
                lane(&staged, base, S_POS + 1),
                lane(&staged, base, S_POS + 2)
            ),
            position
        );
        assert_eq!(
            Quat::from_xyzw(
                lane(&staged, base, S_QUAT),
                lane(&staged, base, S_QUAT + 1),
                lane(&staged, base, S_QUAT + 2),
                lane(&staged, base, S_QUAT + 3)
            ),
            orientation
        );
        let links = staged.link_count;
        assert!(!staged.set_body_pose(links, position, orientation));
        assert!(!staged.set_body_pose(0, Vec3::NAN, orientation));
        assert!(!staged.set_body_pose(0, position, Quat::from_xyzw(f32::NAN, 0.0, 0.0, 1.0)));
    }

    /// The tether setter writes the floating root's target lanes; a hinged
    /// link (the CPU tether does not exist there), an out-of-range link and
    /// non-finite poses are refused without a write.
    #[test]
    fn set_tether_pose_stages_the_floating_root_target() {
        let (engine, _, _) = chain();
        let mut staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        let position = Vec3::new(0.5, -0.25, 1.0);
        let orientation = Quat::from_rotation_y(0.3);
        assert!(staged.set_tether_pose(0, position, orientation));
        assert_eq!(
            Vec3::new(
                f32::from_bits(constant(&staged, 0, C_TETHER_P)),
                f32::from_bits(constant(&staged, 0, C_TETHER_P + 1)),
                f32::from_bits(constant(&staged, 0, C_TETHER_P + 2)),
            ),
            position
        );
        assert_eq!(
            Quat::from_xyzw(
                f32::from_bits(constant(&staged, 0, C_TETHER_Q)),
                f32::from_bits(constant(&staged, 0, C_TETHER_Q + 1)),
                f32::from_bits(constant(&staged, 0, C_TETHER_Q + 2)),
                f32::from_bits(constant(&staged, 0, C_TETHER_Q + 3)),
            ),
            orientation
        );
        let before = staged.constants.clone();
        assert!(!staged.set_tether_pose(1, position, orientation));
        assert!(!staged.set_tether_pose(staged.link_count, position, orientation));
        assert!(!staged.set_tether_pose(0, Vec3::NAN, orientation));
        assert!(!staged.set_tether_pose(0, position, Quat::from_xyzw(0.0, 0.0, 0.0, f32::NAN)));
        // Floating kind alone is not enough: the CPU tether needs the root
        // (`Floating && parent.is_none()`), so a floating-kind record below a
        // parent is refused too.
        staged.constants[C_WORDS as usize + C_KIND as usize] = KIND_FLOATING;
        assert!(!staged.set_tether_pose(1, position, orientation));
        staged.constants[C_WORDS as usize + C_KIND as usize] = KIND_REVOLUTE;
        assert_eq!(staged.constants, before);
    }

    /// Stages `bindings` on a fresh chain and expects `set_pose` to reject
    /// them (the panic message is the test's `should_panic` contract).
    fn stage_pose_panic(bindings: &[GpuPoseBinding]) {
        let (engine, _, _) = chain();
        let mut staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        staged.set_pose(&GpuPoseInput {
            bindings,
            joints: 2,
        });
    }

    /// A binding whose parent is outside the chain is refused: the kernel
    /// indexes the parent's state record directly.
    #[test]
    #[should_panic(expected = "outside the chain")]
    fn set_pose_rejects_a_parent_outside_the_chain() {
        stage_pose_panic(&[GpuPoseBinding {
            joint: 0,
            parent: Some(2),
            parent_scale: Vec3::ONE,
        }]);
    }

    /// A binding that names itself as parent is refused (the kernel would
    /// read a half-written record).
    #[test]
    #[should_panic(expected = "its own parent")]
    fn set_pose_rejects_a_self_parent() {
        stage_pose_panic(&[GpuPoseBinding {
            joint: 0,
            parent: Some(0),
            parent_scale: Vec3::ONE,
        }]);
    }

    /// A parent cycle is refused instead of hanging the validation walk.
    #[test]
    #[should_panic(expected = "parent cycle")]
    fn set_pose_rejects_a_parent_cycle() {
        stage_pose_panic(&[
            GpuPoseBinding {
                joint: 0,
                parent: Some(1),
                parent_scale: Vec3::ONE,
            },
            GpuPoseBinding {
                joint: 1,
                parent: Some(0),
                parent_scale: Vec3::ONE,
            },
        ]);
    }

    /// The record-width checks accept a captured chain at its own capacity.
    #[test]
    fn record_width_checks_bound_the_chain() {
        let (engine, _, _) = chain();
        let staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        WgpuAbaSolver::assert_state_records(&staged, staged.link_count);
        WgpuAbaSolver::assert_constant_records(&staged, staged.link_count);
    }

    /// A chain past the buffer capacity is refused by the shared link check.
    #[test]
    #[should_panic(expected = "max_links")]
    fn record_width_checks_reject_an_oversized_chain() {
        let (engine, _, _) = chain();
        let staged = GpuAbaChain::capture(&engine, &GpuDriveTick::default());
        WgpuAbaSolver::assert_state_records(&staged, 1);
    }

    /// The impulse clear zeroes exactly the one-shot lanes of every record.
    #[test]
    fn clear_impulse_lanes_zeroes_the_one_shot_words() {
        let mut words = vec![7u32; S_WORDS as usize * 2];
        clear_impulse_lanes(&mut words);
        for record in words.chunks_exact(S_WORDS as usize) {
            assert!(record[..S_EXT_ANG as usize].iter().all(|word| *word == 7));
            assert!(record[S_EXT_ANG as usize..].iter().all(|word| *word == 0));
        }
    }
}
