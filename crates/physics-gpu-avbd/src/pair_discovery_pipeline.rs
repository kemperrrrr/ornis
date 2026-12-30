//! Buffer layout and pipeline creation helpers for [`super::GpuPairDiscovery`].

use ornis_gpu_avbd::broadphase::{
    BODY_WORDS, COUNTER_HEADER, DEFAULT_SLOT_CAP, DISCOVERED_WORDS, EXISTING_WORDS, MAX_BODIES,
    MIN_CELLS,
};

use super::types::{
    ENTRY_BINDINGS, EXISTING_SLOTS_PER_PAIR, GpuPairDiscoveryError, UNIFORM_WORDS,
    next_power_of_two, storage_entry,
};
use crate::runtime::GpuDispatchError;

pub(super) const PIPELINE_COUNT: usize = 3;
pub(super) const NARROW_PIPELINE_INDEX: usize = 2;
pub(super) const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;
/// Byte alignment of every buffer section bound as its own slice (uniform
/// and storage offset alignment required by WebGPU).
pub(super) const SECTION_ALIGN: u64 = 256;
/// Scratch words per body for SAT and feature-distance accumulators; must
/// match `broadphase_geom::WITNESS_WORDS`.
const WITNESS_WORDS_PER_BODY: u64 = 7;

const SHADER_SOURCES: [&str; PIPELINE_COUNT] = [
    include_str!("avbd_broadphase_clear_generated.wgsl"),
    include_str!("avbd_broadphase_insert_generated.wgsl"),
    include_str!("avbd_broadphase_narrow_generated.wgsl"),
];

pub(super) const SHADER_ENTRIES: [&str; PIPELINE_COUNT] =
    ["cs_main_bp_clear", "cs_main_bp_insert", "cs_main_bp_narrow"];

/// Byte plan of the device buffers of one dispatcher.
///
/// WebGPU forbids a read-write storage binding from sharing a usage scope
/// with any other usage of the same buffer, so buffers split by access: the
/// read-only buffer holds the uniform, bodies and existing pairs, the
/// read-write buffer holds the counters and discovered records, and the
/// occupancy buffer is bound read-write by the clear and insert kernels and
/// read-only by the narrowphase kernel. Every section is [`SECTION_ALIGN`]-
/// aligned so it binds as its own buffer slice.
#[derive(Debug)]
pub(super) struct DiscoveryLayout {
    pub(super) max_bodies: u32,
    pub(super) max_pairs: u32,
    pub(super) cells: u32,
    pub(super) slot_cap: u32,
    pub(super) capacity: u32,
    pub(super) buffer_limit: u64,
    pub(super) bodies: u64,
    pub(super) bodies_bytes: u64,
    pub(super) existing: u64,
    pub(super) existing_bytes: u64,
    pub(super) ro_total: u64,
    pub(super) counters: u64,
    pub(super) discovered: u64,
    pub(super) discovered_bytes: u64,
    pub(super) rw_total: u64,
    pub(super) occupancy_bytes: u64,
    pub(super) grid_bytes: u64,
    pub(super) readback_bytes: u64,
}

fn align(offset: u64) -> u64 {
    offset.div_ceil(SECTION_ALIGN) * SECTION_ALIGN
}

impl DiscoveryLayout {
    pub(super) fn compute(
        device: &wgpu::Device,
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
        // Round the discovered-pair capacity up to a power of two: the
        // existing-pair hash table is bounded by twice the capacity and masks
        // slot indices with `table_words - 1`, which requires powers of two.
        let capacity = next_power_of_two(u32::try_from(max_pairs).unwrap_or(u32::MAX));
        let cells = max_bodies.max(MIN_CELLS);
        let slot_cap = DEFAULT_SLOT_CAP;
        let buffer_limit = device
            .limits()
            .max_buffer_size
            .min(device.limits().max_storage_buffer_binding_size);
        let bodies = align(UNIFORM_WORDS as u64 * WORD_BYTES);
        let bodies_bytes = max_bodies as u64 * BODY_WORDS as u64 * WORD_BYTES;
        let existing = align(bodies + bodies_bytes);
        let existing_bytes =
            capacity as u64 * EXISTING_SLOTS_PER_PAIR as u64 * EXISTING_WORDS as u64 * WORD_BYTES;
        let ro_total = existing + existing_bytes;
        let counters = 0u64;
        let discovered = align(COUNTER_HEADER as u64 * WORD_BYTES);
        let discovered_bytes = (capacity as u64 * DISCOVERED_WORDS as u64
            + max_bodies as u64 * WITNESS_WORDS_PER_BODY)
            * WORD_BYTES;
        let rw_total = discovered + discovered_bytes;
        let occupancy_bytes = cells as u64 * WORD_BYTES;
        let grid_bytes = cells as u64 * slot_cap as u64 * WORD_BYTES;
        let readback_bytes = capacity as u64 * DISCOVERED_WORDS as u64 * WORD_BYTES
            + COUNTER_HEADER as u64 * WORD_BYTES;
        let check = |bytes: u64| check_buffer_bytes("device buffer size", bytes, buffer_limit);
        Ok(Self {
            max_bodies,
            max_pairs: capacity,
            cells,
            slot_cap,
            capacity,
            buffer_limit,
            bodies,
            bodies_bytes,
            existing,
            existing_bytes,
            ro_total: check(ro_total)?,
            counters,
            discovered,
            discovered_bytes,
            rw_total: check(rw_total)?,
            occupancy_bytes: check(occupancy_bytes)?,
            grid_bytes: check(grid_bytes)?,
            readback_bytes: check_buffer_bytes(
                "readback buffer size",
                readback_bytes,
                device.limits().max_buffer_size,
            )?,
        })
    }
}

pub(super) fn check_buffer_bytes(
    resource: &'static str,
    bytes: u64,
    limit: u64,
) -> Result<u64, GpuPairDiscoveryError> {
    if bytes == 0 || bytes > limit {
        return Err(GpuPairDiscoveryError::Capacity {
            resource,
            needed: bytes,
            capacity: limit,
        });
    }
    Ok(bytes)
}

pub(super) fn create_storage_buffer(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

pub(super) fn create_readback_buffer(
    device: &wgpu::Device,
    label: &str,
    size: u64,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Buffers bound by the broadphase kernels, grouped by pipeline stage.
pub(super) struct DiscoveryBuffers<'a> {
    pub(super) ro: &'a wgpu::Buffer,
    pub(super) rw: &'a wgpu::Buffer,
    pub(super) occupancy: &'a wgpu::Buffer,
    pub(super) grid: &'a wgpu::Buffer,
    pub(super) pin: &'a wgpu::Buffer,
}

fn buffer_slice<'a>(buffer: &'a wgpu::Buffer, offset: u64, size: u64) -> wgpu::BindingResource<'a> {
    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer,
        offset,
        size: std::num::NonZeroU64::new(size),
    })
}

/// Bind the sections and buffers selected by `bindings` into one bind group.
pub(super) fn create_bind_group(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::BindGroupLayout,
    buffers: &DiscoveryBuffers<'_>,
    plan: &DiscoveryLayout,
    bindings: &[(u32, bool)],
) -> wgpu::BindGroup {
    let mut entries = Vec::with_capacity(bindings.len() + 1);
    entries.push(wgpu::BindGroupEntry {
        binding: 0,
        resource: buffer_slice(buffers.ro, 0, UNIFORM_WORDS as u64 * WORD_BYTES),
    });
    for &(binding, _) in bindings {
        let resource = match binding {
            1 => buffer_slice(
                buffers.rw,
                plan.counters,
                COUNTER_HEADER as u64 * WORD_BYTES,
            ),
            2 => buffer_slice(buffers.ro, plan.bodies, plan.bodies_bytes),
            3 => buffers.grid.as_entire_binding(),
            4 => buffers.pin.as_entire_binding(),
            5 => buffer_slice(buffers.ro, plan.existing, plan.existing_bytes),
            6 => buffer_slice(buffers.rw, plan.discovered, plan.discovered_bytes),
            7 => buffers.occupancy.as_entire_binding(),
            // Bindings come from the fixed ENTRY_BINDINGS table; ids outside
            // the layout's binding set have no resource.
            _ => continue,
        };
        entries.push(wgpu::BindGroupEntry { binding, resource });
    }
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &entries,
    })
}

/// Create the three broadphase pipelines and their bind groups.
///
/// # Errors
/// Returns [`GpuPairDiscoveryError::Capacity`] when the pipeline or bind
/// group count cannot be converted to the fixed arrays.
pub(super) fn build_pipelines(
    device: &wgpu::Device,
    buffers: &DiscoveryBuffers<'_>,
    plan: &DiscoveryLayout,
) -> Result<
    (
        [wgpu::ComputePipeline; PIPELINE_COUNT],
        [wgpu::BindGroup; PIPELINE_COUNT],
        wgpu::BindGroupLayout,
    ),
    GpuPairDiscoveryError,
> {
    let mut pipelines = Vec::with_capacity(PIPELINE_COUNT);
    let mut bind_groups = Vec::with_capacity(PIPELINE_COUNT);
    let mut narrow_layout = None;
    for (index, (source, entry)) in SHADER_SOURCES.iter().zip(SHADER_ENTRIES).enumerate() {
        let mut layout_entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: std::num::NonZeroU64::new(UNIFORM_WORDS as u64 * WORD_BYTES),
            },
            count: None,
        }];
        for &(binding, read_only) in ENTRY_BINDINGS[index] {
            layout_entries.push(storage_entry(binding, read_only));
        }
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(entry),
            entries: &layout_entries,
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(entry),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(entry),
            source: wgpu::ShaderSource::Wgsl((*source).into()),
        });
        pipelines.push(
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&pl),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            }),
        );
        bind_groups.push(create_bind_group(
            device,
            entry,
            &bgl,
            buffers,
            plan,
            ENTRY_BINDINGS[index],
        ));
        if index == NARROW_PIPELINE_INDEX {
            narrow_layout = Some(bgl);
        }
    }
    let to_arr = |name: &'static str| GpuPairDiscoveryError::Capacity {
        resource: name,
        needed: PIPELINE_COUNT as u64,
        capacity: PIPELINE_COUNT as u64,
    };
    let narrow_bgl = narrow_layout.ok_or_else(|| to_arr("narrow bind group layout"))?;
    Ok((
        pipelines.try_into().map_err(|_| to_arr("pipeline count"))?,
        bind_groups
            .try_into()
            .map_err(|_| to_arr("bind group count"))?,
        narrow_bgl,
    ))
}
