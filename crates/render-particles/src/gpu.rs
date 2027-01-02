// qual:allow(srp, file_length=1490) reason: "one subsystem: the particle pass, its pipelines, bind groups, parameter packing and the renderer hooks that record it"
//! The particle GPU pass: ping-pong list buffers, pipelines and recording.
//!
//! One recording of a frame records the frame's compute work into the frame
//! encoder and then the indirect draws:
//!
//! 1. `clear` zeroes the destination counter word and the event ring,
//! 2. `simulate` integrates the source list, appends the survivors and
//!    records a death or collision event per particle that left,
//! 3. `spawn` appends each emitter's new particles (its own parameter block),
//! 4. `subevents` runs once per sub-emitter and spawns its children from its
//!    parent's events,
//! 5. `args` publishes the clamped live count as the draw-indirect records
//!    (rank windows of the billboard, ribbon and indexed mesh records),
//! 6. when any drawn emitter blends alpha, `pad` and the bitonic `sort`
//!    stages reorder the list far-to-near.
//!
//! The draws alternate the ribbon, sprite and mesh over the sorted windows, so
//! alpha blending composites in depth order instead of style-major. The ribbon
//! stage expands the history of billboard- and mesh-style particles alike.
//!
//! The two list buffers alternate per frame generation: a recording reads
//! one and writes the other, so recording the same generation twice (two
//! views of one frame) writes the same result twice instead of advancing the
//! simulation again.

// qual:allow(srp, max_independent_clusters=8) reason: "the ring/upload, the pipelines, the parameter packing, the sprite binding, the recording, the mesh draw and the renderer hooks are phases of one pass"
use std::collections::HashMap;

use glam::Mat4;
use glam::Vec3;
use ornis_gpu_abi::particles as abi;
use wgpu::util::DeviceExt as _;

use super::EmitterInstance;
use super::EmitterRuntimes;
use super::LookCurve;
use super::MIN_CAPACITY;
use super::ParticleBlend;
use super::ParticleColliderStats;
use super::ParticleColliders;
use super::ParticleField;
use super::ParticleForces;
use super::ParticleParams;
use super::ParticleSettings;
use super::ParticleStyle;
use super::SUB_EMITTER_OWNER_BASE;
use super::SpawnBatch;
use ornis_render_core::DEFERRED_HDR_FORMAT;
use ornis_render_core::MSAA_SAMPLE_COUNT;
use ornis_render_core::MaterialIdx;
use ornis_render_core::MeshSlice;
use ornis_render_core::ResourceKind;
use ornis_render_core::Vertex;
use ornis_render_core::bgl_entry;
use ornis_render_core::compute_pipeline;

use crate::shader;

/// Bytes between uniform parameter blocks: the wgpu default
/// `min_uniform_buffer_offset_alignment` (256) rounded up to cover the
/// parameter block (`PARAM_COLUMNS` `vec4`s; the look curve is the widest
/// part).
const PARAM_STRIDE: u64 = 1024;
const _: () = assert!(ParticleParams::BYTE_SIZE as u64 <= PARAM_STRIDE);

/// Uniform offset alignment wgpu guarantees (`min_uniform_buffer_offset_alignment`
/// limit, 256 on every backend the engine runs).
const UNIFORM_ALIGN: u64 = 256;

// One parameter block must fit inside a stride (the dynamic offset indexes
// whole blocks), and a stride must be a multiple of the offset alignment.
const _: () = assert!(ParticleParams::BYTE_SIZE as u64 <= PARAM_STRIDE);
const _: () = assert!(PARAM_STRIDE.is_multiple_of(UNIFORM_ALIGN));

/// Parameter blocks one recording needs on top of its emitters and
/// sub-emitters: the frame block (index 0), the deferred billboard block, the
/// mesh block and the forward additive/alpha blocks (the last four indices of
/// a slot).
const FIXED_BLOCKS: usize = 5;

/// Distance of the deferred billboard draw block from the end of a slot.
const DEFERRED_BLOCK: usize = 4;
/// Distance of the mesh draw block from the end of a slot.
const MESH_BLOCK: usize = 3;
/// Distance of the forward additive draw block from the end of a slot.
const ADDITIVE_BLOCK: usize = 2;
/// Distance of the forward alpha draw block from the end of a slot.
const ALPHA_BLOCK: usize = 1;

/// Recordings the parameter ring keeps before reusing a slot (the decal
/// upload ring's contract).
const UPLOAD_SLOTS: usize = 4;

/// Counter buffer bytes: the two ping-pong list counts and the event ring's
/// cursor and drop count.
const COUNTER_BYTES: u64 = abi::COUNTER_WORDS as u64 * WORD_BYTES;

/// Event ring bytes: [`EVENT_CAPACITY`](abi::EVENT_CAPACITY) entries of
/// [`EVENT_WORDS`](abi::EVENT_WORDS) words.
const EVENT_BYTES: u64 = abi::EVENT_CAPACITY as u64 * abi::EVENT_WORDS as u64 * WORD_BYTES;

/// Indirect args bytes: the draw window pairs of the billboard, trail and
/// indexed mesh records (see [`ornis_gpu_abi::particles::ARGS_WORDS`]).
const ARGS_BYTES: u64 = abi::ARGS_WORDS as u64 * WORD_BYTES;

/// Collider bytes of one recording: the analytic collider budget.
const COLLIDER_BYTES: u64 = abi::MAX_COLLIDERS as u64 * abi::COLLIDER_WORDS as u64 * WORD_BYTES;

/// Bytes of the collider ring: one slice per recording slot, like the
/// parameter blocks. Without the ring a second recording encoded before the
/// first one is submitted would overwrite the colliders its dispatches read.
const COLLIDER_RING_BYTES: u64 = UPLOAD_SLOTS as u64 * COLLIDER_BYTES;

/// Bytes of one `f32` word.
const WORD_BYTES: u64 = 4;

/// Bytes per RGBA8 texel of the fallback sprite.
const RGBA8_BYTES: u32 = 4;

/// Edge and size of the white fallback sprite: one texel.
const FALLBACK_EXTENT: wgpu::Extent3d = wgpu::Extent3d {
    width: 1,
    height: 1,
    depth_or_array_layers: 1,
};

/// Middle of the NDC depth range, used to unproject the camera axes.
const HALF_NDC: f32 = 0.5;
/// `camera_pos.w` below this marks reverse-Z (`0` reverse, `1` standard).
const REVERSE_Z_W: f32 = 0.5;

/// Compute workgroup size of the kernels (threads of the shader entries).
const WORKGROUP: u32 = abi::WORKGROUP_SIZE;

/// The frame block index inside a recording slot.
const FRAME_BLOCK: usize = 0;

/// Which HDR layer the billboards composite into: the deferred target (one
/// premultiplied draw) or the forward target (an additive and an alpha draw).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleLayer {
    /// Blend into the deferred HDR layer, weighted `1` by the composite.
    Deferred,
    /// Blend into the forward HDR layer, which the composite multiplies by
    /// its alpha: additive particles need their own `ONE/ONE` pipeline.
    Forward,
}

/// Log2 of a power of two.
fn log2(value: u32) -> u32 {
    value.trailing_zeros()
}

/// Bitonic stages of `capacity` (a power of two): `bits * (bits + 1) / 2`.
fn sort_stages(capacity: u32) -> u32 {
    let bits = log2(capacity);
    bits * (bits + 1) / 2
}

/// The `(k_shift, j_shift)` pairs of the bitonic network, in dispatch order.
fn sort_shift_stages(capacity: u32) -> Vec<(u32, u32)> {
    let mut stages = Vec::new();
    let bits = log2(capacity);
    let mut k_shift = 1;
    while k_shift <= bits {
        let mut j_shift = k_shift - 1;
        loop {
            stages.push((k_shift, j_shift));
            if j_shift == 0 {
                break;
            }
            j_shift -= 1;
        }
        k_shift += 1;
    }
    stages
}

/// GPU list capacity: the sum of the emitters' limits (plus the limit of a
/// sub-emitter's child, whose event spawns share the list), rounded up to a
/// power of two (the sort needs one) and at least [`MIN_CAPACITY`].
fn capacity_of(emitters: &[EmitterFrame]) -> u32 {
    let total = emitters.iter().fold(0u32, |sum, emitter| {
        let child = emitter
            .instance
            .emitter
            .sub_emitter
            .as_ref()
            .map_or(0, |sub| sub.emitter.max_particles);
        sum.saturating_add(emitter.instance.emitter.max_particles)
            .saturating_add(child)
    });
    total.max(1).next_power_of_two().max(MIN_CAPACITY)
}

/// One emitter of the current generation: its extracted instance, its spawn
/// reservation, its stable owner id and the emitter-specific parameter
/// columns.
struct EmitterFrame {
    instance: EmitterInstance,
    batch: SpawnBatch,
    /// Stable owner id of the emitter: it attributes events to it across
    /// frames, unlike the emitter's position in this frame's list.
    owner: u32,
    params: ParticleParams,
}

/// One emitter frame: the instance, its reservation and owner id, parameters
/// packed with its stable sprite atlas slot.
fn emitter_frame(
    instance: EmitterInstance,
    batch: SpawnBatch,
    owner: u32,
    tile_slot: u32,
) -> EmitterFrame {
    let params = emitter_params(&instance, tile_slot);
    EmitterFrame {
        instance,
        batch,
        owner,
        params,
    }
}

/// Identity tile: sample the whole bound sprite texture.
pub(crate) const IDENTITY_TILE: super::SpriteTile = [0.0, 0.0, 1.0, 1.0];

/// One frame's packed sprite atlas for particle emitters.
///
/// Emitters with distinct [`ParticleEmitter::texture`](super::ParticleEmitter::texture)
/// values share one bound view. `slots` holds the current frame's UV rectangle
/// for each slot (`0` is the frame-level [`ParticleTexture`](super::ParticleTexture)
/// or its white fallback), while `slot_map` pins each material to a stable slot
/// so live particles keep sampling their own texture across atlas rebuilds.
#[derive(Clone)]
pub struct ParticleSpriteAtlas {
    /// Atlas texture view the particle draw binds.
    pub view: wgpu::TextureView,
    /// Sampler of [`Self::view`].
    pub sampler: wgpu::Sampler,
    /// Current-frame UV rectangle of each atlas slot.
    pub slots: Vec<super::SpriteTile>,
    /// Snapshot of the session-wide material-to-slot bindings used to pack
    /// this frame; the authoritative map lives in the native ECS resource
    /// `ParticleSpriteBindings` (`crate::particles::sprite_atlas`).
    pub slot_map: HashMap<MaterialIdx, u32>,
}

/// One sub-emitter of the current generation: the parent's owner id, the
/// event filter, the children per event and the child emitter's block.
struct SubEmitterFrame {
    /// Stable owner id of the parent emitter (see [`EmitterFrame::owner`]).
    parent: u32,
    /// Mask of the event kinds that spawn children.
    kinds: u32,
    /// Children spawned per event.
    count: u32,
    /// Owner id stamped on the children:
    /// [`SUB_EMITTER_OWNER_BASE`](super::SUB_EMITTER_OWNER_BASE) plus the
    /// parent's, above every parent id so a child's events never re-trigger a
    /// parent.
    child_owner: u32,
    /// The child emitter as an emitter frame; its spawn batch is unused (the
    /// children come from events, not from the frame reservation).
    frame: EmitterFrame,
}

/// The camera values the particle kernels read, snapshotted from the camera
/// uniform.
#[derive(Clone, Copy)]
pub struct ParticleCamera {
    /// Camera view-projection matrix.
    pub view_proj: Mat4,
    /// Inverse view-projection matrix.
    pub inv_view_proj: Mat4,
    /// Camera position in world space.
    pub position: Vec3,
    /// Normalized camera forward direction.
    pub forward: Vec3,
    /// Normalized camera right direction.
    pub right: Vec3,
    /// Normalized camera up direction.
    pub up: Vec3,
    /// World-space eye subtracted from particle positions on the GPU.
    pub view_origin: Vec3,
    /// Depth the scene pass cleared to (`1` standard, `0` reverse-Z).
    pub depth_clear: f32,
}

impl ParticleCamera {
    /// Derivies the camera basis from the uploaded uniform.
    ///
    /// The basis comes from unprojecting the NDC axes with the inverse
    /// view-projection already on the uniform, so no extra matrix is stored
    /// and the result is right for perspective and orthographic cameras.
    pub fn from_matrices(
        view_proj_cols: [[f32; 4]; 4],
        inv_view_proj_cols: [[f32; 4]; 4],
        camera_pos: [f32; 4],
    ) -> Self {
        let view_proj = Mat4::from_cols_array_2d(&view_proj_cols);
        let inv_view_proj = Mat4::from_cols_array_2d(&inv_view_proj_cols);
        let position = Vec3::new(camera_pos[0], camera_pos[1], camera_pos[2]);
        let reverse = camera_pos[3] < REVERSE_Z_W;
        let near_z = if reverse { 1.0 } else { 0.0 };
        let far_z = if reverse { HALF_NDC } else { 1.0 };
        let near = inv_view_proj.project_point3(Vec3::new(0.0, 0.0, near_z));
        let far = inv_view_proj.project_point3(Vec3::new(0.0, 0.0, far_z));
        let left = inv_view_proj.project_point3(Vec3::new(-1.0, 0.0, HALF_NDC));
        let right = inv_view_proj.project_point3(Vec3::new(1.0, 0.0, HALF_NDC));
        let bottom = inv_view_proj.project_point3(Vec3::new(0.0, -1.0, HALF_NDC));
        let top = inv_view_proj.project_point3(Vec3::new(0.0, 1.0, HALF_NDC));
        Self {
            view_proj,
            inv_view_proj,
            position,
            forward: (far - near).normalize_or_zero(),
            right: (right - left).normalize_or_zero(),
            up: (top - bottom).normalize_or_zero(),
            view_origin: Vec3::ZERO,
            depth_clear: if reverse { 0.0 } else { abi::DEPTH_CLEAR },
        }
    }
}

/// GPU resources of one particle list capacity.
pub struct ParticleGpu {
    capacity: u32,
    /// Parameter blocks per recording slot at creation
    /// (`emitters + FIXED_BLOCKS`, grown when a frame has more emitters).
    slot_blocks: usize,
    /// Ping-pong list buffers (`capacity` records each).
    lists: [wgpu::Buffer; 2],
    /// Ping-pong list counts and the event ring's cursor/drops.
    counters: wgpu::Buffer,
    /// Draw-indirect record.
    args: wgpu::Buffer,
    /// Analytic colliders the simulate kernel walks (bounded by
    /// [`ornis_gpu_abi::particles::MAX_COLLIDERS`]), ringed per recording slot
    /// like [`Self::params`].
    colliders: wgpu::Buffer,
    /// Event ring: one bounded entry per particle death or collision hit.
    events: wgpu::Buffer,
    /// Parameter blocks: the recording ring first, then the static sort stages.
    params: wgpu::Buffer,
    /// Bitonic stages of this capacity.
    stages: u32,
    pipelines: ParticlePipelines,
}

impl ParticleGpu {
    /// Byte offset of block `block` of recording slot `slot`.
    fn ring_offset(&self, slot: usize, block: usize) -> u64 {
        (slot * self.slot_blocks + block) as u64 * PARAM_STRIDE
    }

    /// Byte offset of sort stage `stage`.
    fn sort_offset(&self, stage: u32) -> u64 {
        ((UPLOAD_SLOTS * self.slot_blocks) as u32 + stage) as u64 * PARAM_STRIDE
    }

    /// Allocates the buffers and pipelines of `capacity` for `blocks` parameter
    /// blocks per recording (emitters and sub-emitters) and uploads the static
    /// sort blocks.
    // qual:allow(dry, boilerplate) reason: "wgpu descriptors and buffer initializers are struct literals with one non-default field each"
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, capacity: u32, blocks: usize) -> Self {
        let slot_blocks = blocks + FIXED_BLOCKS;
        let state_bytes = capacity as u64 * abi::RECORD_WORDS as u64 * WORD_BYTES;
        let list = |label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: state_bytes,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let lists = [list("particle list a"), list("particle list b")];
        let counters = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("particle counters"),
            contents: &[0u8; COUNTER_BYTES as usize],
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
        });
        let args = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("particle draw args"),
            contents: &[0u8; ARGS_BYTES as usize],
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::INDIRECT
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
        });
        let colliders = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("particle colliders"),
            size: COLLIDER_RING_BYTES,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let events = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("particle events"),
            contents: &[0u8; EVENT_BYTES as usize],
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
        });
        let stages = sort_stages(capacity);
        let params_bytes = ((UPLOAD_SLOTS * slot_blocks) as u64 + stages as u64) * PARAM_STRIDE;
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("particle params"),
            size: params_bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipelines = ParticlePipelines::new(device);
        let sort_base = (UPLOAD_SLOTS * slot_blocks) as u64 * PARAM_STRIDE;
        for (stage, (k_shift, j_shift)) in sort_shift_stages(capacity).into_iter().enumerate() {
            let mut block = ParticleParams::new();
            block.set_lane(abi::COL_LIST, 0, capacity as f32);
            block.set_lane(abi::COL_LIST, 2, k_shift as f32);
            block.set_lane(abi::COL_LIST, abi::LANE_W, j_shift as f32);
            queue.write_buffer(
                &params,
                sort_base + stage as u64 * PARAM_STRIDE,
                bytemuck::bytes_of(&block),
            );
        }
        Self {
            capacity,
            slot_blocks,
            lists,
            counters,
            args,
            colliders,
            events,
            params,
            stages,
            pipelines,
        }
    }

    /// Copies the live list half and counter word of `old` into `self` at
    /// `parity`, clamped to the smaller capacity.
    ///
    /// Called when a capacity or emitter-count change rebuilds the resources.
    /// `parity` is the half the upcoming recording reads: the ping-pong has
    /// just flipped, so it is also the half the last recording wrote. A shrunk
    /// capacity keeps a count above the new list size; the kernels clamp it to
    /// `capacity`.
    fn migrate_live_list(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        old: &ParticleGpu,
        parity: usize,
    ) {
        let records = old.capacity.min(self.capacity);
        let bytes = records as u64 * abi::RECORD_WORDS as u64 * WORD_BYTES;
        encoder.copy_buffer_to_buffer(&old.lists[parity], 0, &self.lists[parity], 0, bytes);
        let offset = parity as u64 * WORD_BYTES;
        encoder.copy_buffer_to_buffer(&old.counters, offset, &self.counters, offset, WORD_BYTES);
    }
}

/// Particle pipelines and their bind group layouts.
struct ParticlePipelines {
    /// Index `0` is the 1x depth binding, index `1` the multisampled one.
    compute: [ComputeSet; 2],
    /// Index `0` is the 1x depth binding, index `1` the multisampled one.
    draw: [DrawSet; 2],
}

/// The compute layout and its seven kernels of one depth sample count.
struct ComputeSet {
    layout: wgpu::BindGroupLayout,
    clear: wgpu::ComputePipeline,
    simulate: wgpu::ComputePipeline,
    spawn: wgpu::ComputePipeline,
    subevents: wgpu::ComputePipeline,
    pad: wgpu::ComputePipeline,
    sort: wgpu::ComputePipeline,
    args: wgpu::ComputePipeline,
}

/// The draw layout and its blend pipelines of one depth sample count.
struct DrawSet {
    layout: wgpu::BindGroupLayout,
    /// Premultiplied alpha, the deferred layer and alpha particles.
    alpha: wgpu::RenderPipeline,
    /// Pure add, additive particles on the forward layer (whose composite
    /// multiplies by the sampled alpha, so `alpha = 0` would erase them).
    additive: wgpu::RenderPipeline,
    /// Indexed draw of the frame's shared mesh, one instance per particle.
    ///
    /// Mesh particles always use the premultiplied-alpha pipeline: a mesh has
    /// no radial coverage of its own, and the additive emitters still get
    /// their `alpha = 0` colour. Only alpha emitters need the sort.
    mesh: wgpu::RenderPipeline,
    /// Trail ribbon of the deferred layer and of alpha particles: the same
    /// premultiplied blend as the billboard, expanded by the trail stage.
    trail: wgpu::RenderPipeline,
    /// Trail ribbon of additive particles on the forward layer.
    trail_additive: wgpu::RenderPipeline,
}

impl ParticlePipelines {
    /// Compiles the particle modules once and builds every pipeline.
    fn new(device: &wgpu::Device) -> Self {
        let module = |source: &'static str, label| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(source)),
            })
        };
        let single = module(shader::wgsl_source(), "particle shader");
        let multisampled = module(
            shader::wgsl_source_for_samples(MSAA_SAMPLE_COUNT),
            "particle shader 4x",
        );
        let compute = |module: &wgpu::ShaderModule, sample_count: u32| {
            let layout = create_compute_layout(device, sample_count);
            let pipeline = |label, entry| compute_pipeline(device, label, &layout, module, entry);
            ComputeSet {
                clear: pipeline("particle clear", shader::CLEAR_ENTRY),
                simulate: pipeline("particle simulate", shader::SIMULATE_ENTRY),
                spawn: pipeline("particle spawn", shader::SPAWN_ENTRY),
                subevents: pipeline("particle subevents", shader::SUBEVENTS_ENTRY),
                pad: pipeline("particle pad", shader::PAD_ENTRY),
                sort: pipeline("particle sort", shader::SORT_ENTRY),
                args: pipeline("particle args", shader::ARGS_ENTRY),
                layout,
            }
        };
        let variant = |multisampled_depth: bool, module: &wgpu::ShaderModule| {
            let layout = create_draw_layout(device, multisampled_depth);
            DrawSet {
                alpha: create_draw_pipeline(
                    device,
                    &layout,
                    module,
                    alpha_blend(),
                    DrawVertex::Billboard,
                ),
                additive: create_draw_pipeline(
                    device,
                    &layout,
                    module,
                    additive_blend(),
                    DrawVertex::Billboard,
                ),
                mesh: create_draw_pipeline(
                    device,
                    &layout,
                    module,
                    alpha_blend(),
                    DrawVertex::Mesh,
                ),
                trail: create_draw_pipeline(
                    device,
                    &layout,
                    module,
                    alpha_blend(),
                    DrawVertex::Trail,
                ),
                trail_additive: create_draw_pipeline(
                    device,
                    &layout,
                    module,
                    additive_blend(),
                    DrawVertex::Trail,
                ),
                layout,
            }
        };
        Self {
            compute: [
                compute(&single, 1),
                compute(&multisampled, MSAA_SAMPLE_COUNT),
            ],
            draw: [variant(false, &single), variant(true, &multisampled)],
        }
    }

    /// Compute set for a frame sample count.
    fn compute_for(&self, sample_count: u32) -> &ComputeSet {
        &self.compute[if sample_count > 1 { 1 } else { 0 }]
    }

    /// Draw set for a frame sample count.
    fn draw_for(&self, sample_count: u32) -> &DrawSet {
        &self.draw[if sample_count > 1 { 1 } else { 0 }]
    }
}

/// A buffer slice binding of `size` bytes at `offset`: the one construction of
/// a [`wgpu::BufferBinding`] the compute group uses.
fn slice_binding(buffer: &wgpu::Buffer, offset: u64, size: u64) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer,
        offset,
        size: std::num::NonZeroU64::new(size),
    })
}

/// One recording's analytic collider storage: the ring buffer and the byte
/// offset of its slot.
struct ColliderSlice<'a> {
    /// Ringed collider buffer.
    buffer: &'a wgpu::Buffer,
    /// Byte offset of this recording's slot.
    offset: u64,
}

impl ComputeSet {
    /// The compute bind group of one list parity over the frame's depth.
    // qual:allow(srp, max_parameters=9) reason: "one argument per binding of the compute group"
    #[allow(clippy::too_many_arguments)]
    fn group(
        &self,
        device: &wgpu::Device,
        params: &wgpu::Buffer,
        src: &wgpu::Buffer,
        dst: &wgpu::Buffer,
        counters: &wgpu::Buffer,
        args: &wgpu::Buffer,
        events: &wgpu::Buffer,
        colliders: ColliderSlice<'_>,
        depth: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        let entries = shader::COMPUTE_RESOURCES
            .iter()
            .map(|resource| wgpu::BindGroupEntry {
                binding: resource.binding,
                resource: match resource.name {
                    "params" => slice_binding(params, 0, shader::PARAM_BYTES),
                    "src" => src.as_entire_binding(),
                    "dst" => dst.as_entire_binding(),
                    "counters" => counters.as_entire_binding(),
                    "args" => args.as_entire_binding(),
                    "events" => events.as_entire_binding(),
                    "colliders" => {
                        slice_binding(colliders.buffer, colliders.offset, COLLIDER_BYTES)
                    }
                    _ => wgpu::BindingResource::TextureView(depth),
                },
            })
            .collect::<Vec<_>>();
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particle compute group"),
            layout: &self.layout,
            entries: &entries,
        })
    }
}

/// Bind group layout of the simulation kernels: the parameter binding takes
/// a dynamic offset (one block per dispatch) and the depth binding is
/// multisampled when the frame is.
fn create_compute_layout(device: &wgpu::Device, sample_count: u32) -> wgpu::BindGroupLayout {
    let entries = shader::COMPUTE_RESOURCES
        .iter()
        .map(|resource| {
            let multisampled =
                sample_count > 1 && matches!(resource.kind, ResourceKind::TextureDepth);
            let mut entry = bgl_entry(resource, multisampled);
            let dynamic = resource.binding == 0;
            if let (
                true,
                wgpu::BindingType::Buffer {
                    has_dynamic_offset, ..
                },
            ) = (dynamic, &mut entry.ty)
            {
                *has_dynamic_offset = true;
            }
            entry
        })
        .collect::<Vec<_>>();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("particle compute layout"),
        entries: &entries,
    })
}

/// Bind group layout of the billboard draw.
fn create_draw_layout(device: &wgpu::Device, multisampled_depth: bool) -> wgpu::BindGroupLayout {
    let entries = shader::DRAW_RESOURCES
        .iter()
        .map(|resource| {
            let multisampled =
                multisampled_depth && matches!(resource.kind, ResourceKind::TextureDepth);
            bgl_entry(resource, multisampled)
        })
        .collect::<Vec<_>>();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("particle draw layout"),
        entries: &entries,
    })
}

/// Premultiplied-alpha blend: the deferred layer and alpha particles.
// qual:allow(dry, boilerplate) reason: "wgpu blend descriptors are struct literals with one non-default field each"
fn alpha_blend() -> wgpu::BlendState {
    wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
    }
}

/// Pure add: additive particles on the forward layer.
// qual:allow(dry, boilerplate) reason: "wgpu blend descriptors are struct literals with one non-default field each"
fn additive_blend() -> wgpu::BlendState {
    wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    }
}

/// Vertex stage of a particle draw pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DrawVertex {
    /// Camera-facing quad: four vertices from `vertex_index`, no buffer.
    Billboard,
    /// The frame's shared mesh: indexed, the g-buffer vertex layout.
    Mesh,
    /// Trail ribbon: two vertices per history point of the particle, no
    /// buffer (the record holds the history).
    Trail,
}

impl DrawVertex {
    /// The translated vertex entry of the stage.
    fn entry(self) -> &'static str {
        match self {
            Self::Billboard => shader::VS_ENTRY,
            Self::Mesh => shader::VS_MESH_ENTRY,
            Self::Trail => shader::VS_TRAIL_ENTRY,
        }
    }

    /// Primitive topology the entry emits.
    fn topology(self) -> wgpu::PrimitiveTopology {
        match self {
            Self::Billboard | Self::Trail => wgpu::PrimitiveTopology::TriangleStrip,
            Self::Mesh => wgpu::PrimitiveTopology::TriangleList,
        }
    }
}

/// Particle draw pipeline: `vertex` stage, the shared fragment stage and
/// `blend`.
fn create_draw_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    module: &wgpu::ShaderModule,
    blend: wgpu::BlendState,
    vertex: DrawVertex,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("particle draw pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    // The mesh stage reads the g-buffer's classic vertex layout; the
    // billboard stage takes no vertex buffer.
    let mesh_buffers = [Some(Vertex::desc())];
    let buffers: &[Option<wgpu::VertexBufferLayout<'_>>] = match vertex {
        DrawVertex::Billboard | DrawVertex::Trail => &[],
        DrawVertex::Mesh => &mesh_buffers,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("particle draw pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(vertex.entry()),
            buffers,
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(shader::FS_ENTRY),
            targets: &[Some(wgpu::ColorTargetState {
                format: DEFERRED_HDR_FORMAT,
                blend: Some(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: vertex.topology(),
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// CPU-side particle state of the renderer: the emitter runtimes, the current
/// generation's spawn reservations and the lazily created GPU resources.
#[derive(Default)]
pub struct ParticleState {
    /// Generation of the last non-empty emitter list.
    generation: u64,
    /// Generation whose compute was last recorded (one recording per
    /// generation advances the list ping-pong, later recordings of the same
    /// generation reuse it).
    recorded: Option<u64>,
    /// Read half of the list ping-pong for [`Self::recorded`].
    parity: usize,
    /// Frame forces and timing of that generation.
    settings: ParticleSettings,
    /// Emitters of that generation.
    emitters: Vec<EmitterFrame>,
    /// Analytic physics colliders the simulate kernel tests this generation.
    colliders: ParticleColliders,
    /// Bounded collider work of the last recording.
    collider_stats: ParticleColliderStats,
    /// Sub-emitters of that generation, after the emitter blocks.
    subs: Vec<SubEmitterFrame>,
    /// Spawn accounting per entity, kept across frames.
    runtimes: EmitterRuntimes,
    /// GPU resources, created on the first draw and rebuilt on growth.
    gpu: Option<ParticleGpu>,
    /// Whether the trail draw was enabled at least once: sticky, because the
    /// live list may still hold ribbon particles after the emitter that
    /// spawned them stops asking for a trail (disabled, or `trail_length`
    /// back to `0`). Only a fresh state starts without it.
    trail: bool,
    /// Next parameter ring slot.
    next_slot: usize,
    /// Simulation time of the current generation, in seconds: the sum of the
    /// frame deltas of the generations recorded before it. Accumulated in
    /// `f64` so small frame deltas are not lost after hours of simulation;
    /// [`crate::params::EvolutionShift`] packs it into the frame block for the
    /// turbulence evolution.
    simulation_time: f64,
    /// Frame delta of the latest generation, sanitized like the reference.
    simulation_dt: f32,
    /// Frame delta of the generation that last took its simulation time,
    /// added to [`Self::simulation_time`] when the next generation is
    /// recorded for the first time.
    timed_dt: f32,
    /// Generation whose simulation time was already taken, so recording the
    /// same generation again reuses its time instead of advancing the clock.
    timed: Option<u64>,
    /// Packed sprite atlas of the frame; `None` uses the single
    /// `Self::texture` view (or its white fallback).
    pub atlas: Option<ParticleSpriteAtlas>,
    /// Host-provided sprite base-colour view; `None` binds the white
    /// fallback.
    texture: Option<wgpu::TextureView>,
    /// Sampler of `Self::texture`; `None` binds the fallback linear sampler.
    sampler: Option<wgpu::Sampler>,
    /// Lazily created white 1x1 fallback view of an untextured sprite.
    fallback: Option<wgpu::TextureView>,
    /// Lazily created linear clamp sampler of the fallback.
    fallback_sampler: Option<wgpu::Sampler>,
}

impl ParticleState {
    /// Replaces the frame's emitters and advances their spawn accounting.
    ///
    /// Emitters that disappeared lose their runtime (and its owner id is
    /// retired, see [`EmitterRuntimes`]); disabled ones keep it but spawn
    /// nothing. An empty enabled set records no work, so the frame stays
    /// bit-identical to one without the pass.
    pub fn update(&mut self, emitters: &[EmitterInstance], settings: ParticleSettings) {
        let present = emitters
            .iter()
            .map(|instance| (instance.entity, instance.slot))
            .collect::<Vec<_>>();
        self.runtimes.retain_present(&present);
        let settings = settings.sanitized();
        self.emitters.clear();
        self.subs.clear();
        for instance in emitters {
            if !instance.emitter.enabled {
                continue;
            }
            if instance.emitter.trail_length > 0 {
                self.trail = true;
            }
            let runtime = self.runtimes.entry(instance.entity, instance.slot);
            let batch = runtime.advance(&instance.emitter, settings.dt);
            let owner = runtime.owner;
            let tile_slot = self.tile_slot_for(instance.emitter.texture);
            self.emitters
                .push(emitter_frame(instance.clone(), batch, owner, tile_slot));
        }
        // A sub-emitter consumes its parent's events: the parent's stable
        // owner id identifies it, and the child owner ids live in the range
        // above every parent so a child's own events attribute to nothing.
        for frame in &self.emitters {
            let Some(sub) = &frame.instance.emitter.sub_emitter else {
                continue;
            };
            if !sub.emitter.enabled || sub.children() == 0 {
                continue;
            }
            if sub.emitter.trail_length > 0 {
                self.trail = true;
            }
            let child = EmitterInstance::placed(
                frame.instance.entity,
                (*sub.emitter).clone(),
                frame.instance.origin,
                frame.instance.rotation,
            );
            let child_owner = SUB_EMITTER_OWNER_BASE + frame.owner;
            let tile_slot = self.tile_slot_for(child.emitter.texture);
            self.subs.push(SubEmitterFrame {
                parent: frame.owner,
                kinds: sub.on.mask(),
                count: sub.children(),
                child_owner,
                frame: emitter_frame(child, SpawnBatch::default(), child_owner, tile_slot),
            });
        }
        if self.emitters.is_empty() {
            return;
        }
        self.settings = settings;
        self.simulation_dt = settings.dt;
        self.generation = self.generation.wrapping_add(1);
    }

    /// Whether the current generation records any work.
    pub fn is_empty(&self) -> bool {
        self.emitters.is_empty()
    }

    /// Whether any drawn source - a top-level emitter or a sub-emitter child -
    /// uses the mesh style (the mesh pipeline is only recorded then).
    pub fn draws_mesh(&self) -> bool {
        self.emitters
            .iter()
            .any(|emitter| emitter.instance.emitter.style == ParticleStyle::Mesh)
            || self
                .subs
                .iter()
                .any(|sub| sub.frame.instance.emitter.style == ParticleStyle::Mesh)
    }

    /// Whether any drawn source - a top-level emitter or a sub-emitter child -
    /// uses the billboard style.
    pub fn draws_billboard(&self) -> bool {
        self.emitters
            .iter()
            .any(|emitter| emitter.instance.emitter.style == ParticleStyle::Billboard)
            || self
                .subs
                .iter()
                .any(|sub| sub.frame.instance.emitter.style == ParticleStyle::Billboard)
    }

    /// Whether any drawn source blends premultiplied alpha, which needs the
    /// far-to-near sort.
    pub fn blends_alpha(&self) -> bool {
        self.emitters
            .iter()
            .any(|emitter| emitter.instance.emitter.blend == ParticleBlend::Alpha)
            || self
                .subs
                .iter()
                .any(|sub| sub.frame.instance.emitter.blend == ParticleBlend::Alpha)
    }

    /// Event ring capacity of the frame: zero without sub-emitters, so a frame
    /// that cannot consume events records none.
    fn event_capacity(&self) -> f32 {
        if self.subs.is_empty() {
            0.0
        } else {
            abi::EVENT_CAPACITY as f32
        }
    }

    /// Rebuilds the GPU resources for the current capacity and block count.
    ///
    /// The flip of the caller points `parity` at the half the last recording
    /// wrote: the live list and its count migrate into the rebuilt buffers
    /// instead of restarting empty.
    fn rebuild_gpu(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        parity: usize,
    ) {
        let capacity = capacity_of(&self.emitters);
        let next = ParticleGpu::new(
            device,
            queue,
            capacity,
            self.emitters.len() + self.subs.len(),
        );
        if let Some(old) = self.gpu.take() {
            next.migrate_live_list(encoder, &old, parity);
        }
        self.gpu = Some(next);
    }

    /// Stable atlas slot of `material`, falling back to slot `0` (the
    /// frame-level texture) when no atlas or no slot is present.
    fn tile_slot_for(&self, material: Option<MaterialIdx>) -> u32 {
        material
            .and_then(|index| self.atlas.as_ref()?.slot_map.get(&index).copied())
            .unwrap_or(0)
    }

    /// Current-frame UV rectangles of all atlas slots; identity without
    /// an atlas so the legacy single-texture path stays bit-identical.
    fn tile_table(&self) -> [super::SpriteTile; abi::MAX_SPRITE_TILES] {
        let mut table = [IDENTITY_TILE; abi::MAX_SPRITE_TILES];
        if let Some(atlas) = &self.atlas {
            for (slot, rect) in table.iter_mut().enumerate() {
                *rect = atlas.slots.get(slot).copied().unwrap_or(IDENTITY_TILE);
            }
        }
        table
    }

    /// Sets the sprite base-colour texture and sampler; `None` unbinds them
    /// and the draw uses the white fallback.
    pub fn set_texture(
        &mut self,
        texture: Option<wgpu::TextureView>,
        sampler: Option<wgpu::Sampler>,
    ) {
        self.texture = texture;
        self.sampler = sampler;
    }

    /// Replaces the analytic collider set the simulate kernel tests.
    pub fn set_colliders(&mut self, colliders: ParticleColliders) {
        self.colliders = colliders;
    }

    /// Bounded collider work of the last recording: colliders uploaded, the
    /// drops of the budget, the uploaded bytes and the worst-case query count.
    pub fn collider_stats(&self) -> ParticleColliderStats {
        self.collider_stats
    }

    /// This frame's sprite view and sampler: the packed atlas when present,
    /// otherwise the host texture or the lazily created white fallback with
    /// its linear clamp sampler.
    fn sprite(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> SpriteBinding {
        if let Some(atlas) = &self.atlas {
            return SpriteBinding {
                view: atlas.view.clone(),
                sampler: atlas.sampler.clone(),
            };
        }
        let view = match &self.texture {
            Some(texture) => texture.clone(),
            None => ensure_white_view(&mut self.fallback, device, queue),
        };
        let sampler = match &self.sampler {
            Some(sampler) => sampler.clone(),
            None => ensure_linear_sampler(&mut self.fallback_sampler, device),
        };
        SpriteBinding { view, sampler }
    }

    /// Records the simulation, the optional sort and the indirect draws.
    ///
    /// `depth` is the frame's hardware depth (multisampled at 4x, where the
    /// compute kernels read sample 0), `target` the single-sample forward
    /// HDR layer and `mesh` the frame's shared mesh (the geometry a mesh-style
    /// emitter instances; `None` draws billboards only).
    // qual:allow(srp, max_parameters=9) reason: "the frame's inputs: device, queue, encoder, camera, depth, target, sample count, layer and the shared mesh"
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        camera: &ParticleCamera,
        depth: &wgpu::TextureView,
        target: &wgpu::TextureView,
        sample_count: u32,
        layer: ParticleLayer,
        mesh: Option<MeshSlice<'_>>,
    ) {
        if self.is_empty() {
            return;
        }
        let sprite = self.sprite(device, queue);
        let capacity = capacity_of(&self.emitters);
        let index_count = mesh.map_or(0, |mesh| mesh.num_indices);
        // The mesh draw needs both a mesh-style emitter (top-level or a
        // sub-emitter child) and an indexed mesh: the shared mesh is the only
        // geometry a mesh particle can instance.
        let draw_mesh = index_count > 0 && self.draws_mesh();
        // The ribbon draw stays on once a trail emitter existed: the live list
        // can outlive the emitter's trail setting (it keeps drawing sprites of
        // particles whose record still carries a history), so disabling the
        // emitter or setting `trail_length` back to `0` must not cut the
        // ribbons of those particles (see [`ParticleState::trail`]).
        let draw_trail = self.trail;
        let alpha = self.blends_alpha();
        let billboard = self.draws_billboard();
        let plan = DrawPlan::new(alpha, billboard, draw_mesh, draw_trail);
        // The list ping-pong advances once per recorded generation, not per
        // `set_particles`: a frame that never records (4x plan, forward-only
        // plan, skipped submit) must not flip the parity, or the next
        // recorded frame would read the half that was not written and
        // overwrite the live list.
        if self.recorded != Some(self.generation) {
            self.recorded = Some(self.generation);
            self.parity = 1 - self.parity;
        }
        let parity = self.parity;
        let slot_blocks = self.emitters.len() + self.subs.len() + FIXED_BLOCKS;
        if self.gpu.as_ref().map(|gpu| (gpu.capacity, gpu.slot_blocks))
            != Some((capacity, slot_blocks))
        {
            self.rebuild_gpu(device, queue, encoder, parity);
        }
        if self.gpu.is_some() {
            advance_simulation_clock(self);
        }
        let Some(gpu) = self.gpu.as_ref() else {
            return;
        };
        let slot = self.next_slot;
        self.next_slot = (slot + 1) % UPLOAD_SLOTS;
        let mut frame = frame_params(
            self,
            capacity,
            if parity == 0 { 1.0 } else { 0.0 },
            index_count,
            self.event_capacity(),
            camera,
            self.tile_table(),
        );
        frame.set_lane(abi::COL_DRAW, 0, f32::from_bits(plan.windows));
        upload_blocks(queue, gpu, slot, &frame, &self.emitters, &self.subs);
        upload_colliders(queue, gpu, slot, &self.colliders);
        self.collider_stats = self.colliders.stats(capacity);
        record_compute(
            self,
            gpu,
            device,
            encoder,
            depth,
            sample_count,
            slot,
            parity,
            plan,
        );
        record_draw(
            gpu,
            device,
            encoder,
            slot,
            parity,
            depth,
            target,
            sample_count,
            layer,
            &sprite,
            mesh,
            plan,
        );
    }
}

/// Frame particle states grouped by force set.
///
/// One [`ParticleState`] owns a single simulation list and a single force
/// uniform. Emitters with different effective forces therefore get separate
/// states (and separate simulation/draw passes), so four effects in one frame
/// really follow their own gravity, drag and field while a frame with one
/// force set behaves exactly as before. States are matched by force set
/// across frames to keep spawn accounting and live particles continuous.
#[derive(Default)]
pub struct ParticleStates {
    /// One state per distinct force set of the current frame.
    groups: Vec<(ParticleForces, ParticleState)>,
    /// Shared sprite base-colour view, applied to every state.
    texture: Option<wgpu::TextureView>,
    /// Shared sampler of [`Self::texture`].
    sampler: Option<wgpu::Sampler>,
    /// Shared packed sprite atlas, applied to every state.
    atlas: Option<ParticleSpriteAtlas>,
    /// Shared analytic physics colliders, applied to every state.
    colliders: ParticleColliders,
}

impl ParticleStates {
    /// Replaces the frame's emitters and advances their spawn accounting,
    /// grouping them by the force set each group carries.
    ///
    /// States with equal [`ParticleForces`] share one simulation list; an
    /// empty group list clears the pass, leaving the frame bit-identical to
    /// one without particles.
    pub fn update(&mut self, groups: &[(Vec<EmitterInstance>, ParticleForces)], dt: f32) {
        let mut previous = std::mem::take(&mut self.groups);
        let mut next = Vec::with_capacity(groups.len());
        for (emitters, forces) in groups {
            let mut state = match previous
                .iter()
                .position(|(installed, _)| installed == forces)
            {
                Some(index) => previous.remove(index).1,
                None => ParticleState::default(),
            };
            state.set_texture(self.texture.clone(), self.sampler.clone());
            state.atlas = self.atlas.clone();
            state.set_colliders(self.colliders.clone());
            state.update(emitters, forces.settings(dt));
            next.push((*forces, state));
        }
        self.groups = next;
    }

    /// Whether no group records any work.
    pub fn is_empty(&self) -> bool {
        self.groups.iter().all(|(_, state)| state.is_empty())
    }

    /// Records every group's simulation and indirect draws.
    // qual:allow(srp, max_parameters=9) reason: "the frame's inputs: device, queue, encoder, camera, depth, target, sample count, layer and the shared mesh"
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        camera: &ParticleCamera,
        depth: &wgpu::TextureView,
        target: &wgpu::TextureView,
        sample_count: u32,
        layer: ParticleLayer,
        mesh: Option<MeshSlice<'_>>,
    ) {
        for (_, state) in &mut self.groups {
            state.record(
                device,
                queue,
                encoder,
                camera,
                depth,
                target,
                sample_count,
                layer,
                mesh,
            );
        }
    }

    /// Sets the sprite base-colour texture and sampler of every state.
    pub fn set_texture(
        &mut self,
        texture: Option<wgpu::TextureView>,
        sampler: Option<wgpu::Sampler>,
    ) {
        self.texture = texture.clone();
        self.sampler = sampler.clone();
        for (_, state) in &mut self.groups {
            state.set_texture(texture.clone(), sampler.clone());
        }
    }

    /// Sets the packed sprite atlas of every state.
    pub fn set_atlas(&mut self, atlas: Option<ParticleSpriteAtlas>) {
        self.atlas = atlas.clone();
        for (_, state) in &mut self.groups {
            state.atlas = atlas.clone();
        }
    }

    /// Replaces the analytic colliders of every state.
    pub fn set_colliders(&mut self, colliders: ParticleColliders) {
        self.colliders = colliders.clone();
        for (_, state) in &mut self.groups {
            state.set_colliders(colliders.clone());
        }
    }

    /// Bounded collider work summed over the groups of the last recording.
    pub fn collider_stats(&self) -> ParticleColliderStats {
        let mut total = ParticleColliderStats::default();
        for (_, state) in &self.groups {
            let stats = state.collider_stats();
            total.colliders += stats.colliders;
            total.dropped += stats.dropped;
            total.upload_bytes += stats.upload_bytes;
            total.query_budget += stats.query_budget;
        }
        total
    }

    /// Slot map of the installed sprite atlas, for submit tests.
    #[doc(hidden)]
    pub fn sprite_atlas_slot_map(&self) -> Option<std::collections::HashMap<MaterialIdx, u32>> {
        self.atlas.as_ref().map(|atlas| atlas.slot_map.clone())
    }

    /// Force sets and emitter counts of the current groups, for tests.
    #[cfg(test)]
    pub(crate) fn groups_for_test(&self) -> Vec<(ParticleForces, usize)> {
        self.groups
            .iter()
            .map(|(forces, state)| (*forces, state.emitters.len()))
            .collect()
    }
}

/// Uploads one recording's collider words into its ring slot: one bounded
/// write of at most `MAX_COLLIDERS · COLLIDER_WORDS · 4` bytes.
fn upload_colliders(
    queue: &wgpu::Queue,
    gpu: &ParticleGpu,
    slot: usize,
    colliders: &ParticleColliders,
) {
    let words = colliders.words();
    if !words.is_empty() {
        queue.write_buffer(
            &gpu.colliders,
            slot as u64 * COLLIDER_BYTES,
            bytemuck::cast_slice(&words),
        );
    }
}

/// Uploads the parameter blocks of one recording: the frame block, one merged
/// spawn block per emitter, one block per sub-emitter and the four draw
/// blocks.
// qual:allow(srp, max_parameters=6) reason: "one argument per upload input: queue, gpu state, ring slot, frame block, emitter blocks and sub-emitter blocks"
fn upload_blocks(
    queue: &wgpu::Queue,
    gpu: &ParticleGpu,
    slot: usize,
    frame: &ParticleParams,
    emitters: &[EmitterFrame],
    subs: &[SubEmitterFrame],
) {
    // The frame block carries the whole spawn reservation; each emitter block
    // carries its cumulative offset, so the spawn slots of a frame are a
    // deterministic (emitter, birth) sequence after the survivors.
    let total_spawns = emitters
        .iter()
        .fold(0u32, |sum, emitter| sum.saturating_add(emitter.batch.count));
    let mut frame_block = *frame;
    frame_block.set_lane(abi::COL_SPAWN, 1, f32::from_bits(total_spawns));
    upload_block(queue, gpu, slot, FRAME_BLOCK, &frame_block);
    let mut spawn_offset = 0u32;
    for (index, emitter) in emitters.iter().enumerate() {
        let mut block = merge_emitter(&frame_block, emitter);
        block.set_lane(abi::COL_SPAWN, 0, f32::from_bits(spawn_offset));
        block.set_lane(abi::COL_SPAWN, 2, emitter.owner as f32);
        upload_block(queue, gpu, slot, index + 1, &block);
        spawn_offset = spawn_offset.saturating_add(emitter.batch.count);
    }
    // The sub-emitter blocks follow the emitter blocks: their kernel reads the
    // ring and spawns at the parent's owner id with the child's own fields.
    for (index, sub) in subs.iter().enumerate() {
        let mut block = merge_emitter(&frame_block, &sub.frame);
        block.set_lane(abi::COL_EVENT, 0, sub.parent as f32);
        block.set_lane(abi::COL_EVENT, 1, sub.kinds as f32);
        block.set_lane(abi::COL_EVENT, 2, sub.count as f32);
        block.set_lane(abi::COL_EVENT_CHILD, 0, sub.child_owner as f32);
        upload_block(queue, gpu, slot, 1 + emitters.len() + index, &block);
    }
    // The four draw blocks sit at the end of the slot, so their indices do
    // not move with the emitter count. Each pipeline draws one style: the
    // deferred billboard, the mesh, and the forward layer's additive and
    // alpha billboards. Mode `0` is additive, `1` premultiplied alpha: the
    // forward vertex stage collapses particles of the other mode, because
    // the forward layer's composite multiplies by the sampled alpha and one
    // pipeline cannot serve both blends. The ribbon pipelines share those
    // blocks and ignore the style lane, so both history styles draw.
    let deferred_block = gpu.slot_blocks - DEFERRED_BLOCK;
    let mesh_block = gpu.slot_blocks - MESH_BLOCK;
    let additive_block = gpu.slot_blocks - ADDITIVE_BLOCK;
    let alpha_block = gpu.slot_blocks - ALPHA_BLOCK;
    let mut deferred_frame = frame_block;
    deferred_frame.set_lane(abi::COL_VIEW, 0, abi::STYLE_BILLBOARD);
    upload_block(queue, gpu, slot, deferred_block, &deferred_frame);
    let mut mesh_frame = frame_block;
    mesh_frame.set_lane(abi::COL_VIEW, 0, abi::STYLE_MESH);
    upload_block(queue, gpu, slot, mesh_block, &mesh_frame);
    let mut additive_frame = frame_block;
    additive_frame.set_lane(abi::COL_VIEW, 0, abi::STYLE_BILLBOARD);
    additive_frame.set_lane(abi::COL_VIEW, 2, 0.0);
    upload_block(queue, gpu, slot, additive_block, &additive_frame);
    let mut alpha_frame = frame_block;
    alpha_frame.set_lane(abi::COL_VIEW, 0, abi::STYLE_BILLBOARD);
    alpha_frame.set_lane(abi::COL_VIEW, 2, 1.0);
    upload_block(queue, gpu, slot, alpha_block, &alpha_frame);
}

/// The sprite base-colour view and sampler bound by the billboard draw.
struct SpriteBinding {
    /// Base-colour texture of the sprite.
    view: wgpu::TextureView,
    /// Sampler of [`Self::view`].
    sampler: wgpu::Sampler,
}

/// White 1x1 RGBA8 view bound by an untextured sprite, created once.
fn ensure_white_view(
    slot: &mut Option<wgpu::TextureView>,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> wgpu::TextureView {
    if let Some(view) = slot {
        return view.clone();
    }
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle sprite fallback"),
        size: FALLBACK_EXTENT,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        texture.as_image_copy(),
        &[u8::MAX; RGBA8_BYTES as usize],
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(RGBA8_BYTES),
            rows_per_image: Some(1),
        },
        FALLBACK_EXTENT,
    );
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    *slot = Some(view.clone());
    view
}

/// Linear clamp sampler of the fallback sprite, created once.
fn ensure_linear_sampler(slot: &mut Option<wgpu::Sampler>, device: &wgpu::Device) -> wgpu::Sampler {
    if let Some(sampler) = slot {
        return sampler.clone();
    }
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("particles linear clamp"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    });
    *slot = Some(sampler.clone());
    sampler
}

/// Fill the frame-wide parameter block: timing, forces, camera, the
/// destination counter word, the event ring capacity and the analytic collider
/// bound.
// qual:allow(srp, max_parameters=7) reason: "one argument per uniform source: state, list bounds, draw counts, event capacity, camera and the sprite tile table"
fn frame_params(
    state: &ParticleState,
    capacity: u32,
    counter_write: f32,
    index_count: u32,
    event_capacity: f32,
    camera: &ParticleCamera,
    tiles: [super::SpriteTile; abi::MAX_SPRITE_TILES],
) -> ParticleParams {
    let settings = &state.settings;
    let colliders = &state.colliders;
    let mut params = ParticleParams::new();
    params.set_lane(abi::COL_FRAME, 0, settings.dt);
    params.set_lane(abi::COL_LIST, 0, capacity as f32);
    params.set_lane(abi::COL_LIST, 1, counter_write);
    params.set_lane(abi::COL_EVENT, abi::LANE_W, event_capacity);
    params.set_lane(abi::COL_STEP, 0, settings.drag);
    params.set_vec3(abi::COL_GRAVITY, 0, settings.gravity);
    params.set_lane(abi::COL_GRAVITY, abi::LANE_W, settings.soft_distance);
    params.set_vec3(abi::COL_WIND, 0, settings.wind);
    params.set_lane(abi::COL_WIND, abi::LANE_W, camera.depth_clear);
    let (mode, restitution, friction) = settings.collision.lanes();
    params.set_lane(abi::COL_COLLISION, 0, mode);
    params.set_lane(abi::COL_COLLISION, 1, restitution);
    params.set_lane(abi::COL_COLLISION, 2, friction);
    params.set_lane(abi::COL_COLLIDERS, 0, colliders.len() as f32);
    params.set_lane(abi::COL_COLLIDERS, 1, abi::MAX_COLLIDERS as f32);
    params.set_lane(abi::COL_TILE, 0, 0.0);
    for (slot, tile) in tiles.iter().enumerate() {
        params.set_column(abi::COL_TILE_TABLE + slot, *tile);
    }
    pack_field(&mut params, settings.field);
    let shift = crate::params::EvolutionShift::for_field(settings.field, state.simulation_time);
    params.set_lane(
        abi::COL_ANGULAR,
        abi::LANE_EVOLUTION_FRACTION,
        shift.fraction,
    );
    params.set_lane(
        abi::COL_ANGULAR,
        abi::LANE_EVOLUTION_CELL,
        f32::from_bits(shift.cell),
    );
    // Draw mode of the frame block: `-1` draws every particle (the draw
    // blocks narrow it per style and blend mode); lane 1 is the index count
    // of the frame's shared mesh as a bitcast `u32`, `0` without one.
    params.set_lane(abi::COL_VIEW, 0, abi::STYLE_ALL);
    params.set_lane(abi::COL_VIEW, 1, f32::from_bits(index_count));
    params.set_lane(abi::COL_VIEW, 2, abi::STYLE_ALL);
    params.set_vec3(abi::COL_CAMERA, 0, camera.position);
    params.set_lane(abi::COL_CAMERA, abi::LANE_W, camera.forward.x);
    params.set_lane(abi::COL_FORWARD, 0, camera.forward.y);
    params.set_lane(abi::COL_FORWARD, 1, camera.forward.z);
    params.set_lane(abi::COL_FORWARD, 2, camera.right.x);
    params.set_lane(abi::COL_FORWARD, abi::LANE_W, camera.right.y);
    params.set_lane(abi::COL_RIGHT, 0, camera.right.z);
    params.set_lane(abi::COL_RIGHT, 1, camera.up.x);
    params.set_lane(abi::COL_RIGHT, 2, camera.up.y);
    params.set_lane(abi::COL_RIGHT, abi::LANE_W, camera.up.z);
    params.set_mat4(abi::COL_VIEW_PROJ, camera.view_proj);
    params.set_mat4(abi::COL_INV_VIEW_PROJ, camera.inv_view_proj);
    params.set_vec3(abi::COL_VIEW_ORIGIN, 0, camera.view_origin);
    params
}

/// Packs the force field into its two uniform columns.
fn pack_field(params: &mut ParticleParams, field: ParticleField) {
    let (kind, center) = field.kind_and_center();
    params.set_lane(abi::COL_FIELD, 0, kind as f32);
    params.set_vec3(abi::COL_FIELD, 1, center);
    let (strength, radius_or_octaves, frequency) = field.params();
    params.set_lane(abi::COL_FIELD_PARAMS, 0, strength);
    params.set_lane(abi::COL_FIELD_PARAMS, 1, radius_or_octaves);
    params.set_lane(abi::COL_FIELD_PARAMS, 2, frequency);
}

/// The emitter-specific columns of one spawn block.
fn emitter_params(instance: &EmitterInstance, tile_slot: u32) -> ParticleParams {
    let mut params = ParticleParams::new();
    let emitter = &instance.emitter;
    params.set_vec3(abi::COL_ORIGIN, 0, instance.origin);
    params.set_vec3(abi::COL_SHAPE, 0, emitter.shape_extent);
    params.set_lane(
        abi::COL_SHAPE,
        abi::LANE_W,
        emitter.shape.kernel_id() as f32,
    );
    params.set_vec3(abi::COL_EMIT, 0, instance.direction);
    params.set_lane(abi::COL_STEP, 1, emitter.lifetime[0]);
    params.set_lane(abi::COL_STEP, 2, emitter.lifetime[1]);
    params.set_lane(abi::COL_STEP, abi::LANE_W, emitter.spread_cos());
    params.set_lane(abi::COL_SPEED, 0, emitter.speed[0]);
    params.set_lane(abi::COL_SPEED, 1, emitter.speed[1]);
    params.set_lane(abi::COL_SPEED, 2, emitter.size[0]);
    params.set_lane(abi::COL_SPEED, abi::LANE_W, emitter.size[1]);
    params.set_lane(abi::COL_ANGULAR, 0, emitter.angular_speed[0]);
    params.set_lane(abi::COL_ANGULAR, 1, emitter.angular_speed[1]);
    let (rate, frames, columns, rows) = emitter.flipbook.lanes();
    params.set_lane(abi::COL_FLIPBOOK, 0, rate);
    params.set_lane(abi::COL_FLIPBOOK, 1, frames);
    params.set_lane(abi::COL_FLIPBOOK, 2, columns);
    params.set_lane(abi::COL_FLIPBOOK, abi::LANE_W, rows);
    params.set_lane(
        abi::COL_FLIPBOOK_MODE,
        0,
        emitter.flipbook.mode.kernel_id() as f32,
    );
    params.set_lane(abi::COL_TRAIL, 0, emitter.trail_length as f32);
    params.set_lane(abi::COL_TILE, 0, tile_slot as f32);
    params.set_column(abi::COL_COLOR_START, emitter.color_start.to_array());
    params.set_column(abi::COL_COLOR_END, emitter.color_end.to_array());
    let curve = LookCurve::from_keys(&emitter.curve);
    params.set_lane(abi::COL_CURVE, 0, curve.count as f32);
    for (index, key) in curve.keys.iter().enumerate() {
        let column = abi::COL_CURVE_KEY + index * abi::CURVE_KEY_COLUMNS;
        params.set_lane(column, 0, key.time);
        params.set_lane(column, 1, key.size);
        params.set_lane(column, 2, key.color.x);
        params.set_lane(column, abi::LANE_W, key.color.y);
        params.set_lane(column + 1, 0, key.color.z);
        params.set_lane(column + 1, 1, key.color.w);
    }
    params.set_lane(abi::COL_VIEW, 0, emitter.style.kernel_id() as f32);
    params.set_lane(abi::COL_VIEW, abi::LANE_W, emitter.blend.alpha_flag());
    params
}

/// The frame block with one emitter's spawn fields overlaid.
fn merge_emitter(frame: &ParticleParams, emitter: &EmitterFrame) -> ParticleParams {
    let mut params = *frame;
    let overlay = &emitter.params;
    params.set_lane(abi::COL_FRAME, 1, emitter.batch.count as f32);
    params.set_lane(abi::COL_FRAME, 2, f32::from_bits(emitter.batch.first_birth));
    params.set_lane(
        abi::COL_FRAME,
        abi::LANE_W,
        f32::from_bits(emitter.instance.emitter.seed),
    );
    params.set_column(abi::COL_ORIGIN, overlay.column(abi::COL_ORIGIN));
    params.set_column(abi::COL_SHAPE, overlay.column(abi::COL_SHAPE));
    params.set_column(abi::COL_EMIT, overlay.column(abi::COL_EMIT));
    for lane in 1..ornis_gpu_abi::particles::VEC4_LANES {
        params.set_lane(abi::COL_STEP, lane, overlay.lane(abi::COL_STEP, lane));
    }
    params.set_column(abi::COL_SPEED, overlay.column(abi::COL_SPEED));
    params.set_column(abi::COL_ANGULAR, overlay.column(abi::COL_ANGULAR));
    params.set_column(abi::COL_FLIPBOOK, overlay.column(abi::COL_FLIPBOOK));
    params.set_column(
        abi::COL_FLIPBOOK_MODE,
        overlay.column(abi::COL_FLIPBOOK_MODE),
    );
    params.set_column(abi::COL_TRAIL, overlay.column(abi::COL_TRAIL));
    params.set_column(abi::COL_TILE, overlay.column(abi::COL_TILE));
    params.set_column(abi::COL_COLOR_START, overlay.column(abi::COL_COLOR_START));
    params.set_column(abi::COL_COLOR_END, overlay.column(abi::COL_COLOR_END));
    for offset in 0..abi::CURVE_COLUMNS {
        let column = abi::COL_CURVE + offset;
        params.set_column(column, overlay.column(column));
    }
    params.set_lane(abi::COL_VIEW, 0, overlay.lane(abi::COL_VIEW, 0));
    params.set_lane(
        abi::COL_VIEW,
        abi::LANE_W,
        overlay.lane(abi::COL_VIEW, abi::LANE_W),
    );
    params
}

/// Records one compute dispatch as its own pass.
///
/// A pass boundary is a usage scope: wgpu inserts the storage barrier, so the
/// next dispatch sees the atomic counter and list writes of this one. Several
/// dispatches inside one pass are not ordered against each other on every
/// backend (Metal runs them without an implicit barrier), which produced stale
/// counter reads in the parity tests.
// qual:allow(srp, max_parameters=6) reason: "one argument per dispatch input: encoder, label, pipeline, bind group, dynamic offset and workgroup count"
fn dispatch_once(
    encoder: &mut wgpu::CommandEncoder,
    label: &str,
    pipeline: &wgpu::ComputePipeline,
    group: &wgpu::BindGroup,
    offset: u32,
    groups: u32,
) {
    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some(label),
        timestamp_writes: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, group, &[offset]);
    pass.dispatch_workgroups(groups, 1, 1);
}

/// Records the compute chain of one recording into the frame encoder.
// qual:allow(srp, max_parameters=9) reason: "one argument per dispatch input: the state, the gpu resources, the device, the encoder, the frame depth, the sample count, the ring slot, the parity and the draw plan"
#[allow(clippy::too_many_arguments)]
fn record_compute(
    state: &ParticleState,
    gpu: &ParticleGpu,
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    depth: &wgpu::TextureView,
    sample_count: u32,
    slot: usize,
    parity: usize,
    plan: DrawPlan,
) {
    let compute = gpu.pipelines.compute_for(sample_count);
    let group = compute.group(
        device,
        &gpu.params,
        &gpu.lists[parity],
        &gpu.lists[1 - parity],
        &gpu.counters,
        &gpu.args,
        &gpu.events,
        ColliderSlice {
            buffer: &gpu.colliders,
            offset: slot as u64 * COLLIDER_BYTES,
        },
        depth,
    );
    let groups = capacity_groups(gpu.capacity);
    let frame_offset = gpu.ring_offset(slot, FRAME_BLOCK) as u32;
    dispatch_once(
        encoder,
        "particle clear",
        &compute.clear,
        &group,
        frame_offset,
        1,
    );
    dispatch_once(
        encoder,
        "particle simulate",
        &compute.simulate,
        &group,
        frame_offset,
        groups,
    );
    for (index, emitter) in state.emitters.iter().enumerate() {
        if emitter.batch.count == 0 {
            continue;
        }
        let offset = gpu.ring_offset(slot, index + 1) as u32;
        dispatch_once(
            encoder,
            "particle spawn",
            &compute.spawn,
            &group,
            offset,
            emitter.batch.count.div_ceil(WORKGROUP),
        );
    }
    // The sub-emitter pass runs after every regular spawn (their slots are a
    // prefix) and before args (which counts the children it appended).
    let event_groups = capacity_groups(abi::EVENT_CAPACITY);
    for (index, _) in state.subs.iter().enumerate() {
        let offset = gpu.ring_offset(slot, state.emitters.len() + 1 + index) as u32;
        dispatch_once(
            encoder,
            "particle subevents",
            &compute.subevents,
            &group,
            offset,
            event_groups,
        );
    }
    dispatch_once(
        encoder,
        "particle args",
        &compute.args,
        &group,
        frame_offset,
        1,
    );
    if plan.alpha {
        record_sort(encoder, gpu, compute, &group, frame_offset);
    }
}

/// Records the sentinel padding and the bitonic stages of an alpha frame.
fn record_sort(
    encoder: &mut wgpu::CommandEncoder,
    gpu: &ParticleGpu,
    compute: &ComputeSet,
    group: &wgpu::BindGroup,
    frame_offset: u32,
) {
    let groups = capacity_groups(gpu.capacity);
    dispatch_once(
        encoder,
        "particle pad",
        &compute.pad,
        group,
        frame_offset,
        groups,
    );
    let pairs = (gpu.capacity / 2).div_ceil(WORKGROUP);
    for stage in 0..gpu.stages {
        let offset = gpu.sort_offset(stage) as u32;
        dispatch_once(
            encoder,
            "particle sort",
            &compute.sort,
            group,
            offset,
            pairs,
        );
    }
}

/// Workgroups covering the capacity once per thread of a list walk.
fn capacity_groups(capacity: u32) -> u32 {
    capacity.div_ceil(WORKGROUP)
}

/// Uploads one parameter block into `slot` of the ring.
fn upload_block(
    queue: &wgpu::Queue,
    gpu: &ParticleGpu,
    slot: usize,
    block: usize,
    params: &ParticleParams,
) {
    queue.write_buffer(
        &gpu.params,
        gpu.ring_offset(slot, block),
        bytemuck::bytes_of(params),
    );
}

/// What one recording draws and in how many depth windows.
#[derive(Debug, Clone, Copy)]
struct DrawPlan {
    /// Any emitter blends alpha: the list needs the far-to-near sort.
    alpha: bool,
    /// Draw the shared mesh instances: a mesh-style emitter and an indexed
    /// shared mesh are both present.
    mesh: bool,
    /// Draw trail ribbons: at least one trail emitter has spawned into the
    /// live list.
    trail: bool,
    /// Rank windows the draws alternate over: `1` when the list order is
    /// irrelevant, [`DRAW_WINDOWS`](ornis_gpu_abi::particles::DRAW_WINDOWS)
    /// when billboard, ribbon or mesh draws need depth interleaving.
    windows: u32,
}

impl DrawPlan {
    /// Plans the draws of a list with `billboard`/`mesh`/`trail` draws,
    /// `alpha` when any emitter blends alpha.
    ///
    /// Every pair among the billboard, mesh and ribbon draws interleaves when
    /// alpha blending is active (the ribbon record carries the history of
    /// both billboard- and mesh-style particles, so a mesh-only trail emitter
    /// takes the windows too); ribbons and sprites also interleave without
    /// alpha (live alpha particles of a disabled emitter may still carry a
    /// trail history).
    fn new(alpha: bool, billboard: bool, mesh: bool, trail: bool) -> Self {
        let windows = if (alpha && mesh && (billboard || trail)) || (trail && billboard) {
            abi::DRAW_WINDOWS
        } else {
            1
        };
        Self {
            alpha,
            mesh,
            trail,
            windows,
        }
    }
}

/// Byte offset of indirect record `record` of draw `window`.
fn record_offset(window: u32, record: u32) -> u64 {
    (window * abi::ARGS_WINDOW_WORDS + record) as u64 * WORD_BYTES
}

/// Inputs shared by the draw bind groups of one recording.
struct DrawBindings<'a> {
    /// Device the groups are created on.
    device: &'a wgpu::Device,
    /// Parameter ring and list buffers of the recording.
    gpu: &'a ParticleGpu,
    /// Parameter ring slot of the recording.
    slot: usize,
    /// Read half of the list ping-pong.
    parity: usize,
    /// Frame depth the fragment stage samples.
    depth: &'a wgpu::TextureView,
    /// Sprite base-colour binding.
    sprite: &'a SpriteBinding,
}

impl DrawBindings<'_> {
    /// The draw bind group of parameter block `block` in `layout`.
    fn group(&self, layout: &wgpu::BindGroupLayout, block: usize) -> wgpu::BindGroup {
        let entries = shader::DRAW_RESOURCES
            .iter()
            .map(|resource| wgpu::BindGroupEntry {
                binding: resource.binding,
                resource: match resource.name {
                    "params" => wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.gpu.params,
                        offset: self.gpu.ring_offset(self.slot, block),
                        size: std::num::NonZeroU64::new(shader::PARAM_BYTES),
                    }),
                    "particles" => self.gpu.lists[1 - self.parity].as_entire_binding(),
                    "sprite" => wgpu::BindingResource::TextureView(&self.sprite.view),
                    "sprite_sampler" => wgpu::BindingResource::Sampler(&self.sprite.sampler),
                    _ => wgpu::BindingResource::TextureView(self.depth),
                },
            })
            .collect::<Vec<_>>();
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("particle draw group"),
            layout,
            entries: &entries,
        })
    }
}

/// Draws one window of the alpha interleave: the trail ribbon first (when
/// active, so a particle's head sprite or mesh blends over its own tail), then
/// the billboard record, then the mesh record when the shared mesh draws.
// qual:allow(srp, max_parameters=7) reason: "one argument per draw input: the pass, the gpu state, the pipeline set, the two bind groups, the trail flag and the window"
fn draw_alpha_window(
    pass: &mut wgpu::RenderPass<'_>,
    gpu: &ParticleGpu,
    variant: &DrawSet,
    alpha_group: &wgpu::BindGroup,
    mesh_group: Option<&wgpu::BindGroup>,
    draw_trail: bool,
    window: u32,
) {
    if draw_trail {
        pass.set_pipeline(&variant.trail);
        pass.set_bind_group(0, alpha_group, &[]);
        pass.draw_indirect(&gpu.args, record_offset(window, abi::ARGS_TRAIL));
    }
    pass.set_pipeline(&variant.alpha);
    pass.set_bind_group(0, alpha_group, &[]);
    pass.draw_indirect(&gpu.args, record_offset(window, abi::ARGS_BILLBOARD));
    if let Some(mesh_group) = mesh_group {
        pass.set_pipeline(&variant.mesh);
        pass.set_bind_group(0, mesh_group, &[]);
        pass.draw_indexed_indirect(&gpu.args, record_offset(window, abi::ARGS_MESH));
    }
}

/// Records the indirect billboard, trail ribbon and indexed mesh draws over
/// the destination list, alternating them over the rank windows of the sorted
/// list.
// qual:allow(srp, max_parameters=12) reason: "one argument per draw input: the gpu state, device, encoder, ring slot, parity, depth, target, sample count, layer, sprite binding, shared mesh and the draw plan"
#[allow(clippy::too_many_arguments)]
fn record_draw(
    gpu: &ParticleGpu,
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    slot: usize,
    parity: usize,
    depth: &wgpu::TextureView,
    target: &wgpu::TextureView,
    sample_count: u32,
    layer: ParticleLayer,
    sprite: &SpriteBinding,
    mesh: Option<MeshSlice<'_>>,
    plan: DrawPlan,
) {
    let variant = gpu.pipelines.draw_for(sample_count);
    let bindings = DrawBindings {
        device,
        gpu,
        slot,
        parity,
        depth,
        sprite,
    };
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("particle draw"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let mesh_group = plan
        .mesh
        .then(|| bindings.group(&variant.layout, gpu.slot_blocks - MESH_BLOCK));
    if plan.mesh
        && let Some(mesh) = mesh
    {
        pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
    }
    match layer {
        ParticleLayer::Deferred => {
            let alpha_group = bindings.group(&variant.layout, gpu.slot_blocks - DEFERRED_BLOCK);
            for window in 0..plan.windows {
                draw_alpha_window(
                    &mut pass,
                    gpu,
                    variant,
                    &alpha_group,
                    mesh_group.as_ref(),
                    plan.trail,
                    window,
                );
            }
        }
        ParticleLayer::Forward => {
            // Additive particles are order-independent: every window once.
            let additive_group = bindings.group(&variant.layout, gpu.slot_blocks - ADDITIVE_BLOCK);
            if plan.trail {
                pass.set_pipeline(&variant.trail_additive);
                pass.set_bind_group(0, &additive_group, &[]);
                for window in 0..plan.windows {
                    pass.draw_indirect(&gpu.args, record_offset(window, abi::ARGS_TRAIL));
                }
            }
            pass.set_pipeline(&variant.additive);
            pass.set_bind_group(0, &additive_group, &[]);
            for window in 0..plan.windows {
                pass.draw_indirect(&gpu.args, record_offset(window, abi::ARGS_BILLBOARD));
            }
            let alpha_group = bindings.group(&variant.layout, gpu.slot_blocks - ALPHA_BLOCK);
            for window in 0..plan.windows {
                draw_alpha_window(
                    &mut pass,
                    gpu,
                    variant,
                    &alpha_group,
                    mesh_group.as_ref(),
                    plan.trail,
                    window,
                );
            }
        }
    }
}

#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
impl ParticleGpu {
    /// Ping-pong list `parity` of the last generation.
    pub fn list(&self, parity: usize) -> &wgpu::Buffer {
        &self.lists[parity]
    }

    /// Ping-pong list counts.
    // qual:allow(dry, boilerplate) reason: "a test accessor over a private field; the field stays private to the pass"
    pub fn counters(&self) -> &wgpu::Buffer {
        &self.counters
    }

    /// Draw-indirect record.
    // qual:allow(dry, boilerplate) reason: "a test accessor over a private field; the field stays private to the pass"
    pub fn args(&self) -> &wgpu::Buffer {
        &self.args
    }

    /// Event ring of the last recording.
    // qual:allow(dry, boilerplate) reason: "a test accessor over a private field; the field stays private to the pass"
    pub fn events(&self) -> &wgpu::Buffer {
        &self.events
    }

    /// List capacity in records.
    // qual:allow(dry, boilerplate) reason: "a test accessor over a private field; the field stays private to the pass"
    pub fn capacity(&self) -> u32 {
        self.capacity
    }
}

#[cfg(any(test, feature = "test-util"))]
#[doc(hidden)]
impl ParticleState {
    /// Records `steps` isolated simulation steps of the last recorded
    /// generation into `encoder`: each step is the counter clear followed by
    /// the simulate dispatch, reading the list half that generation read and
    /// writing the other half, so every step does the same work on the same
    /// input. Spawn, args, sort and draw are not recorded. With `timestamps`
    /// (`(query set, begin index, end index)`) the encoder writes a timestamp
    /// before the first and after the last step.
    ///
    /// Returns `false` when no generation was recorded yet.
    #[cfg(any(test, feature = "test-util"))]
    pub fn record_simulate_steps(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        steps: u32,
        timestamps: Option<(&wgpu::QuerySet, u32, u32)>,
    ) -> bool {
        let Some(gpu) = self.gpu.as_ref() else {
            return false;
        };
        if self.recorded != Some(self.generation) {
            return false;
        }
        let slot = (self.next_slot + UPLOAD_SLOTS - 1) % UPLOAD_SLOTS;
        let compute = gpu.pipelines.compute_for(1);
        let group = compute.group(
            device,
            &gpu.params,
            &gpu.lists[self.parity],
            &gpu.lists[1 - self.parity],
            &gpu.counters,
            &gpu.args,
            &gpu.events,
            ColliderSlice {
                buffer: &gpu.colliders,
                offset: slot as u64 * COLLIDER_BYTES,
            },
            depth,
        );
        let groups = capacity_groups(gpu.capacity);
        let frame_offset = gpu.ring_offset(slot, FRAME_BLOCK) as u32;
        if let Some((queries, begin, _)) = timestamps {
            encoder.write_timestamp(queries, begin);
        }
        for _ in 0..steps {
            dispatch_once(
                encoder,
                "particle bench clear",
                &compute.clear,
                &group,
                frame_offset,
                1,
            );
            dispatch_once(
                encoder,
                "particle bench simulate",
                &compute.simulate,
                &group,
                frame_offset,
                groups,
            );
        }
        if let Some((queries, _, end)) = timestamps {
            encoder.write_timestamp(queries, end);
        }
        true
    }

    /// GPU resources of the last generation, if any.
    pub fn gpu(&self) -> Option<&ParticleGpu> {
        self.gpu.as_ref()
    }

    /// List half the last recording wrote (`1 - parity`).
    #[cfg(any(test, feature = "test-util"))]
    pub(crate) fn written_list(&self) -> usize {
        1 - self.parity
    }

    /// Whether the ribbon draw stays enabled (see [`Self::trail`]).
    #[cfg(test)]
    pub(crate) fn draws_trail(&self) -> bool {
        self.trail
    }
}

/// Takes the simulation time of the current generation on its first
/// recording; later recordings of the same generation reuse it.
fn advance_simulation_clock(state: &mut ParticleState) {
    if state.timed != Some(state.generation) {
        if state.timed.is_some() {
            state.simulation_time += f64::from(state.timed_dt);
        }
        state.timed = Some(state.generation);
        state.timed_dt = state.simulation_dt;
    }
}

/// Sets the clock so the next recording starts at `time` seconds.
#[cfg(test)]
pub(crate) fn start_clock_at(state: &mut ParticleState, time: f64) {
    state.simulation_time = time;
    state.timed = Some(u64::MAX);
    state.timed_dt = 0.0;
}

#[cfg(test)]
#[path = "gpu/simulation_clock_tests.rs"]
mod simulation_clock_tests;
