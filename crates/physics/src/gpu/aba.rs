// qual:allow(srp, file_length=518) reason: "one staging module: the chain words, the solver and its device gate share one record contract"
// qual:allow(srp, max_independent_clusters=3) reason: "staging, the device solver and the round-trip test are the three groups of one contract"
//! GPU ragdoll chain step: staging of one Featherstone chain and the device
//! solver over `ornis_gpu_avbd::aba`'s `cs_main_chain`.
//!
//! The kernel is the ABA step of [`FeatherstoneEngine`] plus the ragdoll
//! drive of the app's `ragdoll_sync` (the hinge servo target projected from
//! the animated local rotation), one invocation per chain. This module packs
//! the engine's links into the kernel's word records ([`GpuAbaChain`]),
//! uploads them, dispatches the translated WGSL and reads the state back for
//! the parity gate. The chain stays device-resident between dispatches;
//! only [`WgpuAbaSolver::try_download`] copies it back (tests and tooling,
//! never the frame path).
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
    ABA_CONSTANTS, ABA_PARAMS, ABA_SCRATCH, ABA_STATE, C_AXIS, C_DAMPING, C_DRIVE_AXIS,
    C_DRIVE_STIFF, C_FRICTION, C_INERTIA, C_KIND, C_LIM_HI, C_LIM_LO, C_LIMIT, C_LINEAR, C_MASS,
    C_MOTOR_DAMP, C_MOTOR_MAX, C_PARENT, C_QOFF, C_REF, C_REL_P, C_REL_Q, C_REST_R, C_RPJ, C_S0,
    C_SANG, C_SPEC, C_SPEC_KIND, C_TETHER_P, C_TETHER_Q, C_WORDS, KIND_FIXED, KIND_FLOATING,
    KIND_REVOLUTE, L_WORDS, NONE, P_DT, P_GRAVITY, P_LINKS, P_ORDER, P_ORDER_BASE, P_SCRATCH,
    S_ANGVEL, S_ANIM, S_EXT_ANG, S_EXT_LIN, S_LINVEL, S_POS, S_Q, S_QD, S_QUAT, S_SERVO,
    S_SERVO_DAMP, S_SERVO_KIND, S_SERVO_MAX, S_SERVO_MODEL, S_SERVO_POS, S_SERVO_STIFF,
    S_SERVO_TVEL, S_TORQUE, S_WEIGHT, S_WORDS, T_WORDS,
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
    /// Live blend weight per link (`RagdollBlend::weights`).
    pub weights: &'a [f32],
    /// Per-bone drive binding.
    pub bones: &'a [GpuDriveBone],
}

/// Word records of one chain staged for the device kernel: dispatch
/// parameters, the per-link constant joint frames and the live state.
///
/// [`GpuAbaChain::capture`] mirrors [`FeatherstoneEngine`]'s links exactly
/// (the assembly constants the engine resolved, not a re-derivation), so a
/// device step is comparable to a CPU step link by link.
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

impl GpuAbaChain {
    /// Stages `engine`'s chain plus the drive inputs of one tick.
    // qual:test_helper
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
        let gravity = engine.gravity();
        params[P_GRAVITY as usize] = gravity.x.to_bits();
        params[P_GRAVITY as usize + 1] = gravity.y.to_bits();
        params[P_GRAVITY as usize + 2] = gravity.z.to_bits();
        let mut constants = vec![0u32; link_count * C_WORDS as usize];
        let mut state = vec![0u32; link_count * S_WORDS as usize];
        for (index, link) in links.iter().enumerate() {
            stage_constant(&mut constants, index, link, drive);
            stage_state(&mut state, index, link, drive);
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
    // qual:test_helper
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

    /// Adds one world-frame contact impulse at `point` to chain link `link`
    /// (the GPU mirror of [`FeatherstoneEngine::apply_impulse`]): the kernel
    /// folds it into the next step's bias force as `impulse / dt` and
    /// consumes it, exactly like the CPU's one-shot `ext_impulses` channel
    /// (`docs/ragdoll-design.md` §8.5, §10.4). The linear part acts at the
    /// link's COM, the torque follows from `point`. Out-of-range links and
    /// non-finite inputs are ignored (never a NaN source downstream).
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

/// Device solver over `cs_main_chain`: stages one chain, dispatches the ABA
/// step and (opt-in) downloads the state.
///
/// The chain stays on the device between steps; [`Self::step`] is the frame
/// path and [`Self::try_download`] is the test/tooling readback.
pub struct WgpuAbaSolver {
    device: std::sync::Arc<wgpu::Device>,
    queue: std::sync::Arc<wgpu::Queue>,
    pipeline: wgpu::ComputePipeline,
    bind_group: wgpu::BindGroup,
    params_buf: wgpu::Buffer,
    constants_buf: wgpu::Buffer,
    state_buf: wgpu::Buffer,
    readback_state: wgpu::Buffer,
    /// Largest chain the buffers hold.
    pub max_links: usize,
}

impl WgpuAbaSolver {
    /// Creates the solver on the given wgpu context. `max_links` bounds the
    /// chain size (and therefore every buffer).
    // qual:allow(complexity, max_function_lines=110) reason: "pipeline, bind group and the four chain buffers: one device object's construction"
    // qual:allow(dry, boilerplate) reason: "the wgpu descriptor constructors are the API's shape, not copy-paste"
    // qual:allow(complexity, magic_numbers) reason: "word and byte strides of the record layout"
    pub fn new(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        max_links: usize,
    ) -> Self {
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
            max_links,
        }
    }

    /// Uploads one chain (parameters, constants, state, order). The chain
    /// must fit `max_links`; the kernel reads only the `link_count` staged
    /// records, so the buffer tail is never read and is not zeroed.
    ///
    /// # Panics
    /// When the chain exceeds [`Self::max_links`], a record misses its word
    /// stride, or the order names a link outside the chain.
    // qual:test_helper
    pub fn upload(&self, chain: &GpuAbaChain) {
        assert!(
            chain.link_count <= self.max_links,
            "staged {} links exceed max_links {}",
            chain.link_count,
            self.max_links
        );
        assert_eq!(chain.constants.len(), chain.link_count * C_WORDS as usize);
        assert_eq!(chain.state.len(), chain.link_count * S_WORDS as usize);
        assert!(
            chain
                .order
                .iter()
                .all(|entry| (*entry as usize) < chain.link_count),
            "order names a link outside the staged chain"
        );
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

    /// Writes the tick length into the params record and records the chain
    /// dispatch into `encoder` without submitting or waiting: the frame path
    /// can enqueue the fixed tick next to its other GPU work and consume the
    /// state buffer on the device, while [`Self::step`] keeps the
    /// submit-and-wait form for tests and host code.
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

    /// Dispatches one fixed chain step of `dt` and waits for it. The state
    /// buffer is updated in place; nothing is read back.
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
    // qual:allow(complexity, magic_numbers) reason: "the state record's word stride"
    pub fn try_download(&self, links: usize) -> Result<Vec<u32>, GpuDispatchError> {
        assert!(links <= self.max_links, "download exceeds max_links");
        let size = (links * S_WORDS as usize * 4) as u64;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_aba_chain_dl"),
            });
        encoder.copy_buffer_to_buffer(&self.state_buf, 0, &self.readback_state, 0, size);
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .ok();
        let slice = self.readback_state.slice(..size);
        super::await_map(&self.device, &slice)?;
        let mapped = slice.get_mapped_range()?;
        let words: Vec<u32> = bytemuck::cast_slice(&mapped).to_vec();
        drop(mapped);
        self.readback_state.unmap();
        Ok(words)
    }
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
        staged.apply_impulse(child.index(), point, impulse);
        staged.apply_impulse(child.index(), point, impulse);
        let base = child.index() * S_WORDS as usize;
        let lane = |at: u32| f32::from_bits(staged.state[base + at as usize]);
        assert_eq!(lane(S_EXT_LIN), 0.0);
        assert_eq!(lane(S_EXT_LIN + 1), 2.0 * 2.0);
        assert_eq!(lane(S_EXT_LIN + 2), 0.0);
        // (point - center) × impulse = +Z·2.0, twice.
        assert_eq!(lane(S_EXT_ANG + 2), 2.0 * 2.0);
        staged.apply_impulse(child.index(), Vec3::NAN, impulse);
        staged.apply_impulse(staged.link_count + 1, point, impulse);
        let lin1 = f32::from_bits(staged.state[base + (S_EXT_LIN + 1) as usize]);
        let ang2 = f32::from_bits(staged.state[base + (S_EXT_ANG + 2) as usize]);
        assert_eq!(lin1, 2.0 * 2.0);
        assert_eq!(ang2, 2.0 * 2.0);
    }
}
