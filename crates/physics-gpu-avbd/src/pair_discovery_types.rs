// qual:allow(srp, file_length=672) reason: "one host dispatcher: allocation, staging, pipeline encoding and readback share the same buffer capacities and ABI"
//! Host dispatcher for the device-side AVBD broadphase/narrowphase pair
//! generation (`ornis-gpu-avbd::broadphase`).
//!
//! One [`GpuPairDiscovery::discover`] call stages the body/bounds/pin/existing
//! pair records, encodes the entire grid → candidate → narrowphase → canonical
//! sort pipeline in one command buffer, and reads back only the compacted
//! discovered pair list. No host-side broadphase or narrowphase work runs for
//! supported scenes; overflow is reported as a typed error so the engine can
//! fall back to the CPU reference with an observable counter.

use glam::Vec3;
use ornis_gpu_avbd::broadphase as shader;
use ornis_gpu_avbd::broadphase::BODY_WORDS;

use crate::runtime::GpuDispatchError;

/// Word count of a uniform block (8 `u32`).
pub(super) const UNIFORM_WORDS: u32 = 8;
/// Workgroup size of all broadphase kernels except `init`.
pub(super) const WORKGROUP: u32 = 64;
/// Boolean marker staged as a normal float with odd low mantissa bit.
const FLAG_TRUE: f32 = f32::from_bits(0x3F80_0001);
/// Maximum number of linear probes in the existing-pair hash table.
pub(super) const EXISTING_PROBES: usize = 8;

/// Failure returned by [`GpuPairDiscovery::discover`].
#[derive(Debug, Clone, thiserror::Error)]
pub enum GpuPairDiscoveryError {
    /// Device dispatch, buffer mapping or poll failed.
    #[error(transparent)]
    Dispatch(#[from] GpuDispatchError),
    /// A stage exceeded its allocated capacity; the caller must run the CPU
    /// reference so canonical parity is preserved.
    #[error(
        "GPU pair discovery overflow: {candidates} candidates, {discovered} discoveries, capacity {capacity}"
    )]
    Overflow {
        /// Candidates emitted before overflow.
        candidates: u32,
        /// Discoveries compacted before overflow.
        discovered: u32,
        /// Discovered-pair capacity.
        capacity: u32,
    },
    /// The requested scene does not fit the dispatcher's declared capacities.
    #[error("{resource} requires {needed}, capacity is {capacity}")]
    Capacity {
        /// Resource name.
        resource: &'static str,
        /// Required size.
        needed: u64,
        /// Allocated size.
        capacity: u64,
    },
    /// The sorted key buffer contained a sentinel inside the live prefix.
    #[error("sorted discovery slot {slot} has sentinel key")]
    MalformedSortKey {
        /// Sorted slot index.
        slot: u32,
    },
}

/// One staged body record for the device narrowphase.
#[derive(Clone, Copy, Debug)]
pub struct GpuPairBody {
    /// World position.
    pub position: Vec3,
    /// Conservative bounding radius (exact for spheres and boxes).
    pub bound_radius: f32,
    /// World orientation quaternion `xyzw`.
    pub orientation: [f32; 4],
    /// Linear velocity.
    pub velocity: Vec3,
    /// `0` = sphere, `1` = oriented box.
    pub shape_kind: u32,
    /// Sphere radius, or box half-extents.
    pub shape_param: Vec3,
    /// Collision layer bits.
    pub collision_layer: u32,
    /// Collision mask bits.
    pub collision_mask: u32,
    /// Whether this body is a trigger.
    pub is_trigger: bool,
    /// Whether this body is sleeping.
    pub is_asleep: bool,
    /// Primary friction coefficient.
    pub friction: f32,
    /// Transverse friction coefficient.
    pub friction_transverse: f32,
    /// Whether the body has an anisotropic friction direction.
    pub has_friction_dir: bool,
}

impl GpuPairBody {
    /// Pack into the 24-word device layout asserted against the shader.
    pub fn to_words(&self) -> [f32; BODY_WORDS as usize] {
        let mut words = [0.0f32; BODY_WORDS as usize];
        words[shader::BODY_POS as usize..shader::BODY_POS as usize + 3]
            .copy_from_slice(&self.position.to_array());
        words[shader::BODY_RADIUS as usize] = self.bound_radius;
        words[shader::BODY_ROT as usize..shader::BODY_ROT as usize + 4]
            .copy_from_slice(&self.orientation);
        words[shader::BODY_VEL as usize..shader::BODY_VEL as usize + 3]
            .copy_from_slice(&self.velocity.to_array());
        words[shader::BODY_SHAPE as usize] = f32::from_bits(self.shape_kind);
        words[shader::BODY_PARAM as usize..shader::BODY_PARAM as usize + 3]
            .copy_from_slice(&self.shape_param.to_array());
        words[shader::BODY_LAYER as usize] = f32::from_bits(self.collision_layer);
        words[shader::BODY_MASK as usize] = f32::from_bits(self.collision_mask);
        words[shader::BODY_TRIGGER as usize] = if self.is_trigger { FLAG_TRUE } else { 0.0 };
        words[shader::BODY_ASLEEP as usize] = if self.is_asleep { FLAG_TRUE } else { 0.0 };
        words[shader::BODY_FRICTION as usize] = self.friction;
        words[shader::BODY_FRICTION_TRANSVERSE as usize] = self.friction_transverse;
        words[shader::BODY_FRICTION_DIR as usize] = if self.has_friction_dir {
            FLAG_TRUE
        } else {
            0.0
        };
        words
    }
}

/// One existing persistent pair staged for warmstart normal / existence
/// lookup (stored endpoint order, matching CPU `pair_index`).
#[derive(Clone, Copy, Debug)]
pub struct GpuExistingPair {
    /// Stored first endpoint.
    pub a: u32,
    /// Stored second endpoint.
    pub b: u32,
    /// Stored pair normal `n`.
    pub normal: Vec3,
}

/// Input to one device discovery pass.
#[derive(Clone, Debug)]
pub struct GpuPairDiscoveryInput {
    /// Staged body records, index-aligned with engine handles.
    pub bodies: Vec<GpuPairBody>,
    /// Canonical `(a, b)` pin-joint edges to exclude from contact pairs.
    pub pin_edges: Vec<(u32, u32)>,
    /// Existing persistent pairs in stored endpoint order.
    pub existing: Vec<GpuExistingPair>,
}

/// Output of one device discovery pass.
#[derive(Clone, Debug)]
pub struct GpuPairDiscoveryOutput {
    /// Canonical discovered pairs.
    pub pairs: Vec<GpuDiscoveredPair>,
    /// Candidate pairs emitted by the broadphase before narrowphase.
    pub candidates: u32,
}

/// One canonical discovered pair returned by the device narrowphase.
#[derive(Clone, Debug, PartialEq)]
pub struct GpuDiscoveredPair {
    /// First endpoint (always `< ib`).
    pub ia: u32,
    /// Second endpoint.
    pub ib: u32,
    /// Trigger overlap (no contact pair, no normal or points).
    pub trigger: bool,
    /// Whether a persistent pair already existed.
    pub exists: bool,
    /// Whether this discovery votes to wake its bodies.
    pub wake_vote: bool,
    /// Contact normal (B → A).
    pub normal: Vec3,
    /// Primary friction coefficient.
    pub mu1: f32,
    /// Transverse friction coefficient.
    pub mu2: f32,
    /// Signed separation distance (negative on penetration).
    pub signed: f32,
    /// Local contact levers `(ra_local, rb_local)`.
    pub points: Vec<(Vec3, Vec3)>,
}

pub(super) fn next_power_of_two(n: u32) -> u32 {
    n.max(1).next_power_of_two()
}

pub(super) fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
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

/// `(binding, read_only)` of each generated WGSL entry, in pipeline order.
pub(super) const ENTRY_BINDINGS: [&[(u32, bool)]; 6] = [
    &[(1, false), (2, true)],                        // init
    &[(1, false), (2, true), (3, false)],            // insert
    &[(1, false), (2, true), (3, true), (4, false)], // candidates
    &[
        (1, false),
        (2, true),
        (4, true),
        (5, true),
        (6, true),
        (7, false),
    ], // narrow
    &[(1, false), (4, false), (7, true)],            // sort_init
    &[(4, false)],                                   // sort
];
