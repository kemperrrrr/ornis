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

use std::sync::Arc;

use glam::Vec3;
use ornis_gpu_avbd::broadphase as shader;
use ornis_gpu_avbd::broadphase::BODY_WORDS;
use ornis_gpu_avbd::broadphase::COUNTER_CANDIDATES;
use ornis_gpu_avbd::broadphase::COUNTER_DISCOVERED;
use ornis_gpu_avbd::broadphase::COUNTER_HEADER;
use ornis_gpu_avbd::broadphase::COUNTER_OVERFLOW;
use ornis_gpu_avbd::broadphase::D_EXISTS;
use ornis_gpu_avbd::broadphase::D_IA;
use ornis_gpu_avbd::broadphase::D_IB;
use ornis_gpu_avbd::broadphase::D_MU1;
use ornis_gpu_avbd::broadphase::D_MU2;
use ornis_gpu_avbd::broadphase::D_NORMAL;
use ornis_gpu_avbd::broadphase::D_POINTS;
use ornis_gpu_avbd::broadphase::D_POINTS_OFF;
use ornis_gpu_avbd::broadphase::D_SIGNED;
use ornis_gpu_avbd::broadphase::D_TRIGGER;
use ornis_gpu_avbd::broadphase::D_WAKE;
use ornis_gpu_avbd::broadphase::DEFAULT_SLOT_CAP;
use ornis_gpu_avbd::broadphase::DISCOVERED_WORDS;
use ornis_gpu_avbd::broadphase::EXISTING_A;
use ornis_gpu_avbd::broadphase::EXISTING_B;
use ornis_gpu_avbd::broadphase::EXISTING_N;
use ornis_gpu_avbd::broadphase::EXISTING_WORDS;
use ornis_gpu_avbd::broadphase::MAX_BODIES;
use ornis_gpu_avbd::broadphase::MAX_POINTS;
use ornis_gpu_avbd::broadphase::MIN_CELLS;
use ornis_gpu_avbd::broadphase::PIN_EDGE_WORDS;
use ornis_gpu_avbd::broadphase::SORT_SENTINEL;

use crate::runtime::GpuDispatchError;
use crate::runtime::await_map;

/// Word count of a uniform block (8 `u32`).
const UNIFORM_WORDS: u32 = 8;
/// Workgroup size of all broadphase kernels except `init`.
const WORKGROUP: u32 = 64;
/// Boolean marker staged as a normal float with odd low mantissa bit.
const FLAG_TRUE: f32 = f32::from_bits(0x3F80_0001);
/// Maximum number of linear probes in the existing-pair hash table.
const EXISTING_PROBES: usize = 8;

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

fn next_power_of_two(n: u32) -> u32 {
    n.max(1).next_power_of_two()
}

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

/// `(binding, read_only)` of each generated WGSL entry, in pipeline order.
const ENTRY_BINDINGS: [&[(u32, bool)]; 6] = [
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

/// Device-side broadphase + narrowphase pair generator.
///
/// Capacities are fixed at construction (same policy as
/// [`WgpuAvbdMultiSolver`](crate::WgpuAvbdMultiSolver)): an input that would
/// overflow a buffer returns [`GpuPairDiscoveryError::Overflow`] rather than
/// writing past its bounds.
#[derive(Debug)]
pub struct GpuPairDiscovery {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    pipelines: [wgpu::ComputePipeline; 6],
    uniform_buf: wgpu::Buffer,
    uniform_align: u64,
    counters_buf: wgpu::Buffer,
    bodies_buf: wgpu::Buffer,
    _grid_buf: wgpu::Buffer,
    candidates_buf: wgpu::Buffer,
    pin_edges_buf: wgpu::Buffer,
    existing_buf: wgpu::Buffer,
    discovered_buf: wgpu::Buffer,
    readback_counters: wgpu::Buffer,
    readback_keys: wgpu::Buffer,
    readback_discovered: wgpu::Buffer,
    bind_groups: [wgpu::BindGroup; 6],
    max_bodies: u32,
    max_pairs: u32,
    cells: u32,
    slot_cap: u32,
    candidates_cap: u32,
    sort_capacity: u32,
}

impl GpuPairDiscovery {
    /// Create a pair generator for up to `max_bodies` bodies and
    /// `max_pairs` discovered pairs.
    ///
    /// Requires a device with `max_storage_buffers_per_shader_stage >= 7`
    /// (the same limit as [`MULTI_REQUIRED_STORAGE_BUFFERS`](crate::MULTI_REQUIRED_STORAGE_BUFFERS)).
    ///
    /// # Errors
    /// Returns [`GpuPairDiscoveryError::Dispatch`] when the device exposes
    /// fewer storage buffers or cannot hold the requested capacities.
    // qual:allow(complexity, magic_numbers) reason: "byte and word strides of the staged device ABI and uniform alignment"
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        max_bodies: usize,
        max_pairs: usize,
    ) -> Result<Self, GpuPairDiscoveryError> {
        let required = crate::MULTI_REQUIRED_STORAGE_BUFFERS;
        let actual = device.limits().max_storage_buffers_per_shader_stage;
        if actual < required {
            return Err(GpuDispatchError::StorageBufferLimit { required, actual }.into());
        }
        let max_bodies =
            next_power_of_two(u32::try_from(max_bodies).unwrap_or(u32::MAX)).min(MAX_BODIES + 1);
        let max_pairs = next_power_of_two(u32::try_from(max_pairs).unwrap_or(u32::MAX));
        let cells = max_bodies.max(MIN_CELLS);
        let slot_cap = DEFAULT_SLOT_CAP;
        let candidates_cap = max_bodies
            .saturating_mul(4)
            .saturating_mul(slot_cap)
            .min(max_pairs.saturating_mul(8));
        let sort_capacity = max_pairs;
        let buffer_limit = device
            .limits()
            .max_buffer_size
            .min(device.limits().max_storage_buffer_binding_size);
        let checked = |bytes: u64| -> Result<u64, GpuPairDiscoveryError> {
            if bytes == 0 || bytes > buffer_limit {
                return Err(GpuPairDiscoveryError::Capacity {
                    resource: "device buffer size",
                    needed: bytes,
                    capacity: buffer_limit,
                });
            }
            Ok(bytes)
        };
        let counters_bytes = checked((COUNTER_HEADER as u64 + cells as u64) * 4)?;
        let bodies_bytes = checked(max_bodies as u64 * BODY_WORDS as u64 * 4)?;
        let grid_bytes = checked(cells as u64 * slot_cap as u64 * 4)?;
        let candidates_bytes =
            checked(candidates_cap.max(sort_capacity) as u64 * PIN_EDGE_WORDS as u64 * 4)?;
        let discovered_bytes = checked(
            (sort_capacity as u64 * DISCOVERED_WORDS as u64 + candidates_cap as u64 * 7) * 4,
        )?;
        let existing_bytes = checked(sort_capacity as u64 * 2 * EXISTING_WORDS as u64 * 4)?;
        let pin_edges_bytes = checked(max_bodies as u64 * PIN_EDGE_WORDS as u64 * 4)?;

        let storage = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let readback = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniform_align = device.limits().min_uniform_buffer_offset_alignment as u64;
        let sort_stages = {
            let log2 = (32 - sort_capacity.leading_zeros()) - 1;
            (1..log2).sum::<u32>()
        };
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_avbd_bp_uniform"),
            size: uniform_align * (sort_stages as u64 + 1),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let counters_buf = storage("physics_avbd_bp_counters", counters_bytes);
        let bodies_buf = storage("physics_avbd_bp_bodies", bodies_bytes);
        let grid_buf = storage("physics_avbd_bp_grid", grid_bytes);
        let candidates_buf = storage("physics_avbd_bp_candidates", candidates_bytes);
        let pin_edges_buf = storage("physics_avbd_bp_pin_edges", pin_edges_bytes);
        let existing_buf = storage("physics_avbd_bp_existing", existing_bytes);
        let discovered_buf = storage("physics_avbd_bp_discovered", discovered_bytes);
        let readback_counters = readback(
            "physics_avbd_bp_counters_readback",
            COUNTER_HEADER as u64 * 4,
        );
        let readback_keys = readback("physics_avbd_bp_keys_readback", sort_capacity as u64 * 8);
        let readback_discovered = readback(
            "physics_avbd_bp_discovered_readback",
            sort_capacity as u64 * DISCOVERED_WORDS as u64 * 4,
        );

        let sources = [
            include_str!("avbd_broadphase_init_generated.wgsl"),
            include_str!("avbd_broadphase_insert_generated.wgsl"),
            include_str!("avbd_broadphase_candidates_generated.wgsl"),
            include_str!("avbd_broadphase_narrow_generated.wgsl"),
            include_str!("avbd_broadphase_sort_init_generated.wgsl"),
            include_str!("avbd_broadphase_sort_generated.wgsl"),
        ];
        let entries = [
            "cs_main_bp_init",
            "cs_main_bp_insert",
            "cs_main_bp_candidates",
            "cs_main_bp_narrow",
            "cs_main_bp_sort_init",
            "cs_main_bp_sort",
        ];
        let buffers = [
            &counters_buf,
            &bodies_buf,
            &grid_buf,
            &candidates_buf,
            &pin_edges_buf,
            &existing_buf,
            &discovered_buf,
        ];
        let resource = |binding: u32| -> wgpu::BindGroupEntry<'_> {
            let buffer = buffers[(binding - 1) as usize];
            wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            }
        };
        let mut pipelines = Vec::with_capacity(6);
        let mut bind_groups = Vec::with_capacity(6);
        for (index, (source, entry)) in sources.iter().zip(entries).enumerate() {
            let mut layout_entries = vec![wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: std::num::NonZeroU64::new(UNIFORM_WORDS as u64 * 4),
                },
                count: None,
            }];
            for &(binding, read_only) in ENTRY_BINDINGS[index] {
                layout_entries.push(storage_entry(binding, read_only));
            }
            let bind_group_layout =
                device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some(entry),
                    entries: &layout_entries,
                });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(entry),
                bind_group_layouts: &[Some(&bind_group_layout)],
                immediate_size: 0,
            });
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(entry),
                source: wgpu::ShaderSource::Wgsl((*source).into()),
            });
            pipelines.push(
                device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some(entry),
                    layout: Some(&pipeline_layout),
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                }),
            );
            let mut group_entries = vec![wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniform_buf,
                    offset: 0,
                    size: std::num::NonZeroU64::new(UNIFORM_WORDS as u64 * 4),
                }),
            }];
            for &(binding, _) in ENTRY_BINDINGS[index] {
                group_entries.push(resource(binding));
            }
            bind_groups.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(entry),
                layout: &bind_group_layout,
                entries: &group_entries,
            }));
        }
        let pipelines: [wgpu::ComputePipeline; 6] =
            pipelines
                .try_into()
                .map_err(|_| GpuPairDiscoveryError::Capacity {
                    resource: "pipeline count",
                    needed: 6,
                    capacity: 6,
                })?;
        Ok(Self {
            device,
            queue,
            pipelines,
            uniform_buf,
            uniform_align,
            counters_buf,
            bodies_buf,
            _grid_buf: grid_buf,
            candidates_buf,
            pin_edges_buf,
            existing_buf,
            discovered_buf,
            readback_counters,
            readback_keys,
            readback_discovered,
            bind_groups: bind_groups
                .try_into()
                .map_err(|_| GpuPairDiscoveryError::Capacity {
                    resource: "bind group count",
                    needed: 6,
                    capacity: 6,
                })?,
            max_bodies,
            max_pairs,
            cells,
            slot_cap,
            candidates_cap,
            sort_capacity,
        })
    }

    /// Maximum body count accepted by this dispatcher.
    pub fn max_bodies(&self) -> u32 {
        self.max_bodies
    }

    /// Maximum discovered-pair count accepted by this dispatcher.
    pub fn max_pairs(&self) -> u32 {
        self.max_pairs
    }

    /// Run the whole discovery pipeline in one submission and return the
    /// discovered pairs in canonical `(ia, ib)` order.
    ///
    /// # Errors
    /// Returns [`GpuPairDiscoveryError::Overflow`] when any stage exceeds its
    /// capacity, or [`GpuPairDiscoveryError::Dispatch`] on a device failure.
    // qual:allow(complexity, magic_numbers) reason: "readback word offsets, hash-table probing constants and bitonic stage encoding"
    pub fn discover(
        &self,
        input: &GpuPairDiscoveryInput,
    ) -> Result<GpuPairDiscoveryOutput, GpuPairDiscoveryError> {
        let bodies =
            u32::try_from(input.bodies.len()).map_err(|_| GpuPairDiscoveryError::Capacity {
                resource: "body count",
                needed: input.bodies.len() as u64,
                capacity: self.max_bodies as u64,
            })?;
        if bodies > self.max_bodies {
            return Err(GpuPairDiscoveryError::Capacity {
                resource: "body count",
                needed: bodies as u64,
                capacity: self.max_bodies as u64,
            });
        }
        let pin_count =
            u32::try_from(input.pin_edges.len()).map_err(|_| GpuPairDiscoveryError::Capacity {
                resource: "pin edge count",
                needed: input.pin_edges.len() as u64,
                capacity: self.max_bodies as u64,
            })?;
        if pin_count > self.max_bodies {
            return Err(GpuPairDiscoveryError::Capacity {
                resource: "pin edge count",
                needed: pin_count as u64,
                capacity: self.max_bodies as u64,
            });
        }
        let table_words = next_power_of_two(
            u32::try_from(input.existing.len().saturating_mul(EXISTING_PROBES)).unwrap_or(u32::MAX),
        )
        .max(16)
        .min(self.sort_capacity * 2);
        if input.existing.len() * EXISTING_PROBES > table_words as usize {
            return Err(GpuPairDiscoveryError::Capacity {
                resource: "existing pairs",
                needed: (input.existing.len() * EXISTING_PROBES) as u64,
                capacity: table_words as u64,
            });
        }
        let mut body_words = Vec::with_capacity(input.bodies.len() * BODY_WORDS as usize);
        for body in &input.bodies {
            body_words.extend_from_slice(&body.to_words());
        }
        self.queue
            .write_buffer(&self.bodies_buf, 0, bytemuck::cast_slice(&body_words));
        let mut pin_words = Vec::with_capacity(input.pin_edges.len() * PIN_EDGE_WORDS as usize);
        for &(a, b) in &input.pin_edges {
            pin_words.push(a);
            pin_words.push(b);
        }
        self.queue
            .write_buffer(&self.pin_edges_buf, 0, bytemuck::cast_slice(&pin_words));

        let mut existing_words = vec![0.0f32; table_words as usize * EXISTING_WORDS as usize];
        for word in existing_words.chunks_exact_mut(EXISTING_WORDS as usize) {
            word[EXISTING_A as usize] = f32::from_bits(u32::MAX);
            word[EXISTING_B as usize] = f32::from_bits(u32::MAX);
        }
        for pair in &input.existing {
            let key = pair.a * (MAX_BODIES + 1) + pair.b;
            let hash = key.wrapping_mul(0x9E37_79B9) ^ (key >> 16);
            let mut placed = false;
            for probe in 0..EXISTING_PROBES {
                let slot = ((hash + probe as u32) & (table_words - 1)) as usize;
                let at = slot * EXISTING_WORDS as usize;
                if existing_words[at + EXISTING_A as usize].to_bits() == u32::MAX {
                    existing_words[at + EXISTING_A as usize] = f32::from_bits(pair.a);
                    existing_words[at + EXISTING_B as usize] = f32::from_bits(pair.b);
                    let n = at + EXISTING_N as usize;
                    existing_words[n..n + 3].copy_from_slice(&pair.normal.to_array());
                    placed = true;
                    break;
                }
            }
            if !placed {
                return Err(GpuPairDiscoveryError::Overflow {
                    candidates: 0,
                    discovered: 0,
                    capacity: table_words,
                });
            }
        }
        self.queue
            .write_buffer(&self.existing_buf, 0, bytemuck::cast_slice(&existing_words));

        let log2 = (32 - self.sort_capacity.leading_zeros()) - 1;
        let mut uniforms = [
            bodies,
            pin_count,
            table_words,
            self.cells,
            self.slot_cap,
            self.candidates_cap,
            self.sort_capacity,
            0u32,
        ];
        self.queue
            .write_buffer(&self.uniform_buf, 0, bytemuck::cast_slice(&uniforms));
        let mut stage_shifts = Vec::new();
        for k_shift in 1..log2 {
            for j_shift in (0..k_shift).rev() {
                uniforms[7] = k_shift | (j_shift << 8);
                let offset = (stage_shifts.len() as u64 + 1) * self.uniform_align;
                self.queue
                    .write_buffer(&self.uniform_buf, offset, bytemuck::cast_slice(&uniforms));
                stage_shifts.push((offset, k_shift, j_shift));
            }
        }

        let workgroups = |lanes: u32| lanes.div_ceil(WORKGROUP);
        let check_limit = |groups: u32| -> Result<(), GpuPairDiscoveryError> {
            let actual = self.device.limits().max_compute_workgroups_per_dimension;
            if groups > actual {
                return Err(crate::runtime::GpuDispatchError::WorkgroupLimit {
                    required: groups,
                    actual,
                }
                .into());
            }
            Ok(())
        };
        check_limit(workgroups(self.candidates_cap))?;
        check_limit(workgroups(self.sort_capacity / 2))?;
        let sort_groups = workgroups(self.sort_capacity / 2);

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("physics_avbd_bp_encode"),
            });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("physics_avbd_bp_pass"),
                timestamp_writes: None,
            });
            let dispatch =
                |pass: &mut wgpu::ComputePass<'_>, index: usize, groups: u32, offset: u32| {
                    pass.set_pipeline(&self.pipelines[index]);
                    pass.set_bind_group(0, &self.bind_groups[index], &[offset]);
                    pass.dispatch_workgroups(groups, 1, 1);
                };
            dispatch(&mut pass, 0, 1, 0);
            dispatch(&mut pass, 1, workgroups(bodies.max(1)), 0);
            dispatch(&mut pass, 2, workgroups(bodies.max(1)), 0);
            dispatch(&mut pass, 3, workgroups(self.candidates_cap), 0);
            dispatch(&mut pass, 4, workgroups(self.sort_capacity), 0);
            for &(offset, _, _) in &stage_shifts {
                dispatch(&mut pass, 5, sort_groups, offset as u32);
            }
        }
        encoder.copy_buffer_to_buffer(
            &self.counters_buf,
            0,
            &self.readback_counters,
            0,
            COUNTER_HEADER as u64 * 4,
        );
        encoder.copy_buffer_to_buffer(
            &self.candidates_buf,
            0,
            &self.readback_keys,
            0,
            self.sort_capacity as u64 * 8,
        );
        encoder.copy_buffer_to_buffer(
            &self.discovered_buf,
            0,
            &self.readback_discovered,
            0,
            self.sort_capacity as u64 * DISCOVERED_WORDS as u64 * 4,
        );
        self.queue.submit(Some(encoder.finish()));

        let counters_view = self.readback_counters.slice(..);
        let keys_view = self.readback_keys.slice(..);
        let discovered_view = self.readback_discovered.slice(..);
        await_map(&self.device, &counters_view)?;
        await_map(&self.device, &keys_view)?;
        await_map(&self.device, &discovered_view)?;
        type Readback = (Vec<u32>, Vec<u32>, Vec<f32>);
        let readback = (|| -> Result<Readback, GpuDispatchError> {
            let counters_mapped = counters_view.get_mapped_range()?;
            let keys_mapped = keys_view.get_mapped_range()?;
            let discovered_mapped = discovered_view.get_mapped_range()?;
            Ok((
                bytemuck::cast_slice(&counters_mapped).to_vec(),
                bytemuck::cast_slice(&keys_mapped).to_vec(),
                bytemuck::cast_slice(&discovered_mapped).to_vec(),
            ))
        })();
        self.readback_counters.unmap();
        self.readback_keys.unmap();
        self.readback_discovered.unmap();
        let (counters, keys, discovered) = readback?;
        let count = counters[COUNTER_DISCOVERED as usize];
        let candidate_count = counters[COUNTER_CANDIDATES as usize];
        let overflow = counters[COUNTER_OVERFLOW as usize];
        if overflow != 0 {
            Err(GpuPairDiscoveryError::Overflow {
                candidates: candidate_count,
                discovered: count,
                capacity: self.sort_capacity,
            })
        } else {
            let count = count.min(self.sort_capacity);
            let mut out = Vec::with_capacity(count as usize);
            for slot in 0..count as usize {
                let key = keys[slot * 2];
                if key == SORT_SENTINEL {
                    return Err(GpuPairDiscoveryError::MalformedSortKey { slot: slot as u32 });
                }
                let origin = keys[slot * 2 + 1] as usize;
                if origin >= self.sort_capacity as usize {
                    return Err(GpuPairDiscoveryError::MalformedSortKey { slot: slot as u32 });
                }
                let at = origin * DISCOVERED_WORDS as usize;
                let points = discovered[at + D_POINTS as usize] as u32;
                let mut levers = Vec::with_capacity(points.min(MAX_POINTS) as usize);
                for p in 0..points.min(MAX_POINTS) as usize {
                    let pa = at + D_POINTS_OFF as usize + p * 6;
                    levers.push((
                        Vec3::new(discovered[pa], discovered[pa + 1], discovered[pa + 2]),
                        Vec3::new(discovered[pa + 3], discovered[pa + 4], discovered[pa + 5]),
                    ));
                }
                out.push(GpuDiscoveredPair {
                    ia: discovered[at + D_IA as usize] as u32,
                    ib: discovered[at + D_IB as usize] as u32,
                    trigger: discovered[at + D_TRIGGER as usize] != 0.0,
                    exists: discovered[at + D_EXISTS as usize] != 0.0,
                    wake_vote: discovered[at + D_WAKE as usize] != 0.0,
                    normal: Vec3::new(
                        discovered[at + D_NORMAL as usize],
                        discovered[at + D_NORMAL as usize + 1],
                        discovered[at + D_NORMAL as usize + 2],
                    ),
                    mu1: discovered[at + D_MU1 as usize],
                    mu2: discovered[at + D_MU2 as usize],
                    signed: discovered[at + D_SIGNED as usize],
                    points: levers,
                });
            }
            Ok(GpuPairDiscoveryOutput {
                pairs: out,
                candidates: candidate_count,
            })
        }
    }
}

// Keep the layouts the host packs in sync with the shader constants.
const _: () = {
    assert!(BODY_WORDS == 24);
    assert!(EXISTING_WORDS == 8);
    assert!(DISCOVERED_WORDS == 64);
    assert!(MAX_POINTS == 8);
    assert!(COUNTER_HEADER == 16);
};
