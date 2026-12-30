//! Buffer layout and pipeline creation helpers for [`super::GpuPairDiscovery`].

use ornis_gpu_avbd::broadphase::{
    BODY_WORDS, COUNTER_HEADER, DEFAULT_SLOT_CAP, DISCOVERED_WORDS, EXISTING_WORDS, MAX_BODIES,
    MIN_CELLS, PIN_EDGE_WORDS,
};

use super::types::{
    ENTRY_BINDINGS, GpuPairDiscoveryError, UNIFORM_WORDS, next_power_of_two, storage_entry,
};
use crate::runtime::GpuDispatchError;

pub(super) const PIPELINE_COUNT: usize = 6;
pub(super) const NARROW_PIPELINE_INDEX: usize = 3;
pub(super) const SORT_INIT_PIPELINE_INDEX: usize = 4;
pub(super) const SORT_PIPELINE_INDEX: usize = 5;
pub(super) const WORD_BYTES: u64 = std::mem::size_of::<u32>() as u64;
pub(super) const KEY_RECORD_BYTES: u64 = 2 * WORD_BYTES;
const CANDIDATE_NEIGHBOR_FACTOR: u32 = 4;
const CANDIDATE_PAIR_MULTIPLIER: u32 = 8;
const WITNESS_WORDS_PER_CANDIDATE: u64 = 7;

const SHADER_SOURCES: [&str; PIPELINE_COUNT] = [
    include_str!("avbd_broadphase_init_generated.wgsl"),
    include_str!("avbd_broadphase_insert_generated.wgsl"),
    include_str!("avbd_broadphase_candidates_generated.wgsl"),
    include_str!("avbd_broadphase_narrow_generated.wgsl"),
    include_str!("avbd_broadphase_sort_init_generated.wgsl"),
    include_str!("avbd_broadphase_sort_generated.wgsl"),
];

pub(super) const SHADER_ENTRIES: [&str; PIPELINE_COUNT] = [
    "cs_main_bp_init",
    "cs_main_bp_insert",
    "cs_main_bp_candidates",
    "cs_main_bp_narrow",
    "cs_main_bp_sort_init",
    "cs_main_bp_sort",
];

pub(super) struct DiscoveryLayout {
    pub(super) max_bodies: u32,
    pub(super) max_pairs: u32,
    pub(super) cells: u32,
    pub(super) slot_cap: u32,
    pub(super) candidates_cap: u32,
    pub(super) sort_capacity: u32,
    pub(super) sort_stages: u32,
    pub(super) buffer_limit: u64,
    pub(super) counters_bytes: u64,
    pub(super) bodies_bytes: u64,
    pub(super) grid_bytes: u64,
    pub(super) candidates_bytes: u64,
    pub(super) discovered_bytes: u64,
    pub(super) existing_bytes: u64,
    pub(super) pin_edges_bytes: u64,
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
        let max_pairs = next_power_of_two(u32::try_from(max_pairs).unwrap_or(u32::MAX));
        let cells = max_bodies.max(MIN_CELLS);
        let slot_cap = DEFAULT_SLOT_CAP;
        let candidates_cap = max_bodies
            .saturating_mul(CANDIDATE_NEIGHBOR_FACTOR)
            .saturating_mul(slot_cap)
            .min(max_pairs.saturating_mul(CANDIDATE_PAIR_MULTIPLIER));
        let sort_capacity = max_pairs;
        let log2 = u32::BITS - sort_capacity.leading_zeros() - 1;
        let sort_stages = (1..=log2).sum::<u32>();
        let buffer_limit = device
            .limits()
            .max_buffer_size
            .min(device.limits().max_storage_buffer_binding_size);
        let check = |bytes: u64| check_buffer_bytes("device buffer size", bytes, buffer_limit);
        Ok(Self {
            max_bodies,
            max_pairs,
            cells,
            slot_cap,
            candidates_cap,
            sort_capacity,
            sort_stages,
            buffer_limit,
            counters_bytes: check((COUNTER_HEADER as u64 + cells as u64) * WORD_BYTES)?,
            bodies_bytes: check(max_bodies as u64 * BODY_WORDS as u64 * WORD_BYTES)?,
            grid_bytes: check(cells as u64 * slot_cap as u64 * WORD_BYTES)?,
            candidates_bytes: check(
                candidates_cap.max(sort_capacity) as u64 * PIN_EDGE_WORDS as u64 * WORD_BYTES,
            )?,
            discovered_bytes: check(
                (sort_capacity as u64 * DISCOVERED_WORDS as u64
                    + candidates_cap as u64 * WITNESS_WORDS_PER_CANDIDATE)
                    * WORD_BYTES,
            )?,
            existing_bytes: check(sort_capacity as u64 * 2 * EXISTING_WORDS as u64 * WORD_BYTES)?,
            pin_edges_bytes: check(max_bodies as u64 * PIN_EDGE_WORDS as u64 * WORD_BYTES)?,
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

pub(super) fn create_bind_group(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::BindGroupLayout,
    uniform_buf: &wgpu::Buffer,
    buffers: &[&wgpu::Buffer; 7],
    bindings: &[(u32, bool)],
) -> wgpu::BindGroup {
    let mut entries = Vec::with_capacity(bindings.len() + 1);
    entries.push(wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: uniform_buf,
            offset: 0,
            size: std::num::NonZeroU64::new(UNIFORM_WORDS as u64 * WORD_BYTES),
        }),
    });
    for &(binding, _) in bindings {
        entries.push(wgpu::BindGroupEntry {
            binding,
            resource: buffers[(binding - 1) as usize].as_entire_binding(),
        });
    }
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &entries,
    })
}

pub(super) fn build_pipelines(
    device: &wgpu::Device,
    uniform_buf: &wgpu::Buffer,
    buffers: &[&wgpu::Buffer; 7],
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
                has_dynamic_offset: true,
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
            uniform_buf,
            buffers,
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
