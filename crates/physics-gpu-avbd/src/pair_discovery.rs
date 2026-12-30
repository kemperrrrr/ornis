//! Host dispatcher for the device broadphase/narrowphase pair generator (#621).

#[path = "pair_discovery_codec.rs"]
mod codec;
#[path = "pair_discovery_dispatch.rs"]
mod dispatch;
#[path = "pair_discovery_pipeline.rs"]
mod pipeline;
#[path = "pair_discovery_types.rs"]
mod types;

pub use types::GpuDiscoveredPair;
pub use types::GpuExistingPair;
pub use types::GpuPairBody;
pub use types::GpuPairDiscoveryError;
pub use types::GpuPairDiscoveryInput;
pub use types::GpuPairDiscoveryOutput;

use std::sync::Arc;

use codec::decode_readback;
use ornis_gpu_avbd::broadphase::{
    BODY_WORDS, COUNTER_HEADER, DISCOVERED_WORDS, EXISTING_WORDS, MAX_POINTS,
};
use pipeline::{
    DiscoveryLayout, KEY_RECORD_BYTES, NARROW_PIPELINE_INDEX, PIPELINE_COUNT, SHADER_ENTRIES,
    WORD_BYTES, build_pipelines, create_bind_group, create_readback_buffer, create_storage_buffer,
};
use types::ENTRY_BINDINGS;

pub(super) type ReadbackBuffers = (Vec<u32>, Vec<u32>, Vec<f32>);

#[derive(Debug)]
pub(super) struct PinEdgesState {
    pub(super) buf: wgpu::Buffer,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) capacity: u32,
}

/// Device-side broadphase + narrowphase pair generator.
///
/// Body and pair capacities are fixed at construction (same policy as
/// [`WgpuAvbdMultiSolver`](crate::WgpuAvbdMultiSolver)), while the pin-edge
/// buffer grows on demand up to the device storage-buffer limit.
#[derive(Debug)]
pub struct GpuPairDiscovery {
    pub(super) device: Arc<wgpu::Device>,
    pub(super) queue: Arc<wgpu::Queue>,
    pub(super) pipelines: [wgpu::ComputePipeline; PIPELINE_COUNT],
    pub(super) uniform_buf: wgpu::Buffer,
    pub(super) uniform_align: u64,
    pub(super) buffer_limit: u64,
    pub(super) counters_buf: wgpu::Buffer,
    pub(super) bodies_buf: wgpu::Buffer,
    pub(super) grid_buf: wgpu::Buffer,
    pub(super) candidates_buf: wgpu::Buffer,
    pub(super) pin_edges: std::sync::Mutex<PinEdgesState>,
    pub(super) narrow_bind_group_layout: wgpu::BindGroupLayout,
    pub(super) existing_buf: wgpu::Buffer,
    pub(super) discovered_buf: wgpu::Buffer,
    pub(super) readback_counters: wgpu::Buffer,
    pub(super) readback_keys: wgpu::Buffer,
    pub(super) readback_discovered: wgpu::Buffer,
    pub(super) bind_groups: [wgpu::BindGroup; PIPELINE_COUNT],
    pub(super) max_bodies: u32,
    pub(super) max_pairs: u32,
    pub(super) cells: u32,
    pub(super) slot_cap: u32,
    pub(super) candidates_cap: u32,
    pub(super) sort_capacity: u32,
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
    pub fn new(
        device: Arc<wgpu::Device>,
        queue: Arc<wgpu::Queue>,
        max_bodies: usize,
        max_pairs: usize,
    ) -> Result<Self, GpuPairDiscoveryError> {
        let layout = DiscoveryLayout::compute(&device, max_bodies, max_pairs)?;
        let uniform_align = device.limits().min_uniform_buffer_offset_alignment as u64;
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_avbd_bp_uniform"),
            size: uniform_align * (layout.sort_stages as u64 + 1),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let counters_buf =
            create_storage_buffer(&device, "physics_avbd_bp_counters", layout.counters_bytes);
        let bodies_buf =
            create_storage_buffer(&device, "physics_avbd_bp_bodies", layout.bodies_bytes);
        let grid_buf = create_storage_buffer(&device, "physics_avbd_bp_grid", layout.grid_bytes);
        let candidates_buf = create_storage_buffer(
            &device,
            "physics_avbd_bp_candidates",
            layout.candidates_bytes,
        );
        let pin_edges_buf =
            create_storage_buffer(&device, "physics_avbd_bp_pin_edges", layout.pin_edges_bytes);
        let existing_buf =
            create_storage_buffer(&device, "physics_avbd_bp_existing", layout.existing_bytes);
        let discovered_buf = create_storage_buffer(
            &device,
            "physics_avbd_bp_discovered",
            layout.discovered_bytes,
        );
        let readback_counters = create_readback_buffer(
            &device,
            "physics_avbd_bp_counters_readback",
            COUNTER_HEADER as u64 * WORD_BYTES,
        );
        let readback_keys = create_readback_buffer(
            &device,
            "physics_avbd_bp_keys_readback",
            layout.sort_capacity as u64 * KEY_RECORD_BYTES,
        );
        let readback_discovered = create_readback_buffer(
            &device,
            "physics_avbd_bp_discovered_readback",
            layout.sort_capacity as u64 * DISCOVERED_WORDS as u64 * WORD_BYTES,
        );
        let buffers = [
            &counters_buf,
            &bodies_buf,
            &grid_buf,
            &candidates_buf,
            &pin_edges_buf,
            &existing_buf,
            &discovered_buf,
        ];
        let (pipelines, bind_groups, narrow_bind_group_layout) =
            build_pipelines(&device, &uniform_buf, &buffers)?;
        let narrow_group_init = create_bind_group(
            &device,
            SHADER_ENTRIES[NARROW_PIPELINE_INDEX],
            &narrow_bind_group_layout,
            &uniform_buf,
            &buffers,
            ENTRY_BINDINGS[NARROW_PIPELINE_INDEX],
        );
        let pin_edges = std::sync::Mutex::new(PinEdgesState {
            buf: pin_edges_buf,
            bind_group: narrow_group_init,
            capacity: layout.max_bodies,
        });
        Ok(Self {
            device,
            queue,
            pipelines,
            uniform_buf,
            uniform_align,
            buffer_limit: layout.buffer_limit,
            counters_buf,
            bodies_buf,
            grid_buf,
            candidates_buf,
            pin_edges,
            narrow_bind_group_layout,
            existing_buf,
            discovered_buf,
            readback_counters,
            readback_keys,
            readback_discovered,
            bind_groups,
            max_bodies: layout.max_bodies,
            max_pairs: layout.max_pairs,
            cells: layout.cells,
            slot_cap: layout.slot_cap,
            candidates_cap: layout.candidates_cap,
            sort_capacity: layout.sort_capacity,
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
    pub fn discover(
        &self,
        input: &GpuPairDiscoveryInput,
    ) -> Result<GpuPairDiscoveryOutput, GpuPairDiscoveryError> {
        let (bodies, pin_count) = self.validate_counts(input)?;
        self.check_workgroup_limits()?;
        let pin_state = self.ensure_pin_edges(pin_count)?;
        self.stage_and_submit(input, bodies, pin_count, &pin_state)?;
        let (counters, keys, discovered) = self.readback_buffers()?;
        decode_readback(&counters, &keys, &discovered, self.sort_capacity)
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
