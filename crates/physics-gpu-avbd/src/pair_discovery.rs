//! Host dispatcher for the device-side AVBD broadphase/narrowphase pair
//! generation (`ornis-gpu-avbd::broadphase`).
//!
//! One [`GpuPairDiscovery::discover`] call stages the body/bounds/pin/existing
//! pair records, encodes the clear → 3D-grid insert → fused narrowphase
//! pipeline in one command buffer, and reads back the compacted discovered
//! pair list. The canonical `(ia, ib)` ordering of that list is applied on the
//! host, exactly like the CPU reference orders its own discovered pairs after
//! discovery; no host-side broadphase or narrowphase work runs for supported
//! scenes. Overflow is reported as a typed error so the engine can fall back
//! to the CPU reference with an observable counter.

#[path = "pair_discovery_codec.rs"]
mod codec;
#[path = "pair_discovery_dispatch.rs"]
mod dispatch;
#[path = "pair_discovery_pipeline.rs"]
mod pipeline;
#[path = "pair_discovery_types.rs"]
mod types;

pub use types::GpuContactPoints;
pub use types::GpuDiscoveredPair;
pub use types::GpuExistingPair;
pub use types::GpuPairBody;
pub use types::GpuPairDiscoveryError;
pub use types::GpuPairDiscoveryInput;
pub use types::GpuPairDiscoveryOutput;

use std::sync::Arc;
use std::sync::Mutex;

use ornis_gpu_avbd::broadphase::{
    BODY_WORDS, COUNTER_HEADER, DISCOVERED_WORDS, EXISTING_WORDS, MAX_POINTS, PIN_EDGE_WORDS,
};

use pipeline::{
    DiscoveryBuffers, DiscoveryLayout, PIPELINE_COUNT, WORD_BYTES, build_pipelines,
    check_buffer_bytes, create_readback_buffer, create_storage_buffer,
};

/// Growable pin-edge buffer plus the narrowphase bind group that binds it.
#[derive(Debug)]
pub(super) struct PinEdgesState {
    pub(super) buf: wgpu::Buffer,
    pub(super) bind_group: wgpu::BindGroup,
    pub(super) capacity: u32,
}

/// Reusable host-side staging buffers for one discovery call.
#[derive(Debug, Default)]
pub(super) struct Staging {
    /// Mirror of the read-only buffer as aligned words: every section lives at
    /// its [`DiscoveryLayout`] byte offset divided by four, so the per-call
    /// refresh is one contiguous `queue.write_buffer` over the
    /// uniform/bodies prefix. `u32` storage guarantees the four-byte alignment
    /// `bytemuck` needs when the body/existing regions are viewed as `f32`.
    pub(super) upload: Vec<u32>,
    /// Reusable pin-edge words staged for the narrowphase kernel.
    pub(super) pin_words: Vec<u32>,
    /// Discovered-pair count observed on the previous call, used to size the
    /// readback window to the scene's actual density.
    pub(super) last_count: Option<u32>,
    /// Table size of a sentinel-only existing-pair table already staged, if
    /// the last write left the buffer holding no real pairs.
    pub(super) existing_clean: Option<u32>,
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
    pub(super) resources: DiscoveryDeviceResources,
    pub(in crate::pair_discovery) layout: DiscoveryLayout,
    pub(super) staging: Mutex<Staging>,
}

/// Buffers, pipelines and bind groups allocated for one discovery dispatcher.
#[derive(Debug)]
pub(super) struct DiscoveryDeviceResources {
    pub(super) pipelines: [wgpu::ComputePipeline; PIPELINE_COUNT],
    pub(super) ro_buf: wgpu::Buffer,
    pub(super) rw_buf: wgpu::Buffer,
    pub(super) occupancy_buf: wgpu::Buffer,
    pub(super) grid_buf: wgpu::Buffer,
    pub(super) readback: wgpu::Buffer,
    pub(super) clear_group: wgpu::BindGroup,
    pub(super) insert_group: wgpu::BindGroup,
    pub(super) pin_edges: Mutex<PinEdgesState>,
    pub(super) narrow_bind_group_layout: wgpu::BindGroupLayout,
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
        let ro_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_avbd_bp_read_only"),
            size: layout.ro_total,
            usage: wgpu::BufferUsages::UNIFORM
                | wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let rw_buf = create_storage_buffer(&device, "physics_avbd_bp_read_write", layout.rw_total);
        let occupancy_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("physics_avbd_bp_occupancy"),
            size: layout.occupancy_bytes,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let grid_buf = create_storage_buffer(&device, "physics_avbd_bp_grid", layout.grid_bytes);
        let pin_bytes = check_buffer_bytes(
            "pin edge buffer size",
            layout.max_bodies as u64 * PIN_EDGE_WORDS as u64 * WORD_BYTES,
            layout.buffer_limit,
        )?;
        let pin_buf = create_storage_buffer(&device, "physics_avbd_bp_pin_edges", pin_bytes);
        let readback =
            create_readback_buffer(&device, "physics_avbd_bp_readback", layout.readback_bytes);
        let buffers = DiscoveryBuffers {
            ro: &ro_buf,
            rw: &rw_buf,
            occupancy: &occupancy_buf,
            grid: &grid_buf,
            pin: &pin_buf,
        };
        let (pipelines, bind_groups, narrow_bind_group_layout) =
            build_pipelines(&device, &buffers, &layout)?;
        let [clear_group, insert_group, narrow_group]: [wgpu::BindGroup; PIPELINE_COUNT] =
            bind_groups;
        let pin_edges = Mutex::new(PinEdgesState {
            buf: pin_buf,
            bind_group: narrow_group,
            capacity: layout.max_bodies,
        });
        Ok(Self {
            device,
            queue,
            resources: DiscoveryDeviceResources {
                pipelines,
                ro_buf,
                rw_buf,
                occupancy_buf,
                grid_buf,
                readback,
                clear_group,
                insert_group,
                pin_edges,
                narrow_bind_group_layout,
            },
            layout,
            staging: Mutex::new(Staging::default()),
        })
    }

    /// Maximum body count accepted by this dispatcher.
    pub fn max_bodies(&self) -> u32 {
        self.layout.max_bodies
    }

    /// Device and queue on which this dispatcher runs.
    pub fn device_and_queue(&self) -> (Arc<wgpu::Device>, Arc<wgpu::Queue>) {
        (self.device.clone(), self.queue.clone())
    }

    /// Storage-buffer requirements of this dispatcher: number of buffers per
    /// shader stage and the largest storage buffer the dispatcher binds.
    ///
    /// The main storage buffers have fixed sizes and are bound completely on
    /// every dispatch, regardless of the number of bodies in the current
    /// scene. The readback buffer is not a storage buffer and is limited by
    /// max_buffer_size during construction.
    // qual:api
    pub fn storage_requirements(&self) -> (u32, u64) {
        self.storage_requirements_for_pins(0)
    }

    /// Storage requirements including the pin-edge buffer needed by the
    /// current scene. This buffer grows to a power of two when a scene has
    /// more pin edges than initially allocated.
    pub fn storage_requirements_for_pins(&self, pin_count: usize) -> (u32, u64) {
        let l = &self.layout;
        let pins = if pin_count > l.max_bodies as usize {
            u64::try_from(pin_count)
                .ok()
                .and_then(u64::checked_next_power_of_two)
                .unwrap_or(u64::MAX)
        } else {
            u64::from(l.max_bodies)
        };
        let pin_bytes = pins
            .saturating_mul(PIN_EDGE_WORDS as u64)
            .saturating_mul(WORD_BYTES);
        let largest = [
            l.ro_total,
            l.rw_total,
            l.occupancy_bytes,
            l.grid_bytes,
            pin_bytes,
        ]
        .into_iter()
        .max()
        .unwrap_or(0);
        (crate::MULTI_REQUIRED_STORAGE_BUFFERS, largest)
    }

    /// Whether the underlying adapter is a software (CPU) implementation,
    /// such as lavapipe. Adaptive path selection calibrates every adapter
    /// type in the same way.
    // qual:api
    pub fn software_adapter(&self) -> bool {
        matches!(
            self.device.adapter_info().device_type,
            wgpu::DeviceType::Cpu
        )
    }

    /// Maximum discovered-pair count accepted by this dispatcher.
    pub fn max_pairs(&self) -> u32 {
        self.layout.max_pairs
    }

    /// Run the whole discovery pipeline in one submission and return the
    /// discovered pairs in canonical `(ia, ib)` order.
    ///
    /// The readback copies only a window of the compacted records (twice the
    /// body count, at least 64 records) plus the counters; the remaining
    /// records are fetched in a second, rare submission when a scene produces
    /// more discoveries than the window, so a sparse scene never pays for the
    /// full declared capacity.
    ///
    /// # Errors
    /// Returns [`GpuPairDiscoveryError::Overflow`] when any stage exceeds its
    /// capacity, or [`GpuPairDiscoveryError::Dispatch`] on a device failure.
    pub fn discover(
        &self,
        input: &GpuPairDiscoveryInput,
    ) -> Result<GpuPairDiscoveryOutput, GpuPairDiscoveryError> {
        let counts = self.validate_counts(input)?;
        self.discover_inner(input, counts)
    }

    pub(super) fn validate_counts(
        &self,
        input: &GpuPairDiscoveryInput,
    ) -> Result<(u32, u32), GpuPairDiscoveryError> {
        let bodies =
            u32::try_from(input.bodies.len()).map_err(|_| GpuPairDiscoveryError::Capacity {
                resource: "body count",
                needed: input.bodies.len() as u64,
                capacity: self.layout.max_bodies as u64,
            })?;
        if bodies > self.layout.max_bodies {
            return Err(GpuPairDiscoveryError::Capacity {
                resource: "body count",
                needed: bodies as u64,
                capacity: self.layout.max_bodies as u64,
            });
        }
        let pin_count =
            u32::try_from(input.pin_edges.len()).map_err(|_| GpuPairDiscoveryError::Capacity {
                resource: "pin edge count",
                needed: input.pin_edges.len() as u64,
                capacity: u32::MAX as u64,
            })?;
        Ok((bodies, pin_count))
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
