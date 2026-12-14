//! The meshlet triangle stream in the g-buffer pass (#235), opt-in through
//! [`set_meshlet_triangle_stream`](Renderer3D::set_meshlet_triangle_stream).
//!
//! With the stream on, a meshlet frame culls through
//! [`MeshletCull::record_stream`](crate::meshlet_cull::MeshletCull::record_stream):
//! the kept pairs (a listed instance and one of its level-0 meshlets) are
//! tested triangle by triangle, and the triangles that can produce a
//! fragment go to one index stream. The g-buffer pass draws it with a
//! single `draw_indexed_indirect` through the stream pipelines — the
//! classic g-buffer pipelines over `vs_main_stream`, which decodes each
//! index into its instance and mesh vertex and pulls the vertex from the
//! mesh's vertex buffer bound as storage — then the meshlets' lists (the
//! pairs past the stream's room) and the coarse levels as without it.
//!
//! The stream needs the batch mesh's vertex buffer to be storage-bindable
//! ([`MESH_VERTEX_USAGE`](crate::mesh::MESH_VERTEX_USAGE), the meshes this
//! crate uploads) and within one storage binding, the meshlets' topology
//! (uploaded on the first frame with the stream on), and a frame without
//! the two Hi-Z phases; otherwise the frame draws the meshlets' lists as
//! without it. Its order is not fixed, which the opaque g-buffer does not
//! see. Without the pixel test's target (multisampled, or the pixel culling
//! off) the stream drops only degenerate triangles.

use super::{MeshletDraw, SharedMeshlets};
use crate::mesh::Vertex;
use crate::meshlet_cull::{StreamDraw, TriangleStreamConfig};
use crate::renderer::Renderer3D;
use crate::renderer::gbuffer::{
    GbufferPipeline, gbuffer_render_pipeline, gbuffer_shader_module, gbuffer_targets,
};
use crate::shaders;

/// Bytes of one `f32` word of a vertex row.
const WORD_BYTES: usize = 4;
/// Words of one vertex row the stream pulls: the mesh's [`Vertex`].
pub(super) const VERTEX_WORDS: u32 = (size_of::<Vertex>() / WORD_BYTES) as u32;
/// Binding of the stream's pairs in group 1.
const PAIRS_BINDING: u32 = 0;
/// Binding of the meshlets' topology in group 1.
const TOPOLOGY_BINDING: u32 = 1;
/// Binding of the vertex rows in group 1.
const VERTICES_BINDING: u32 = 2;
/// Binding of the vertex uniform in group 1 (one word, padded to a
/// uniform's 16 bytes).
const UNIFORM_BINDING: u32 = 3;
/// Buffers of group 1, one per binding.
const GROUP_BUFFERS: usize = 4;

/// The stream's configuration for a room of `room` pairs over a vertex
/// buffer of `usage` and `bytes`, with `limit` the device's storage
/// binding size; [`None`] when the stream is off (`room` of `0`) or the
/// buffer cannot be bound as the stream's storage.
pub(super) fn stream_config(
    room: u32,
    (usage, bytes): (wgpu::BufferUsages, u64),
    limit: u64,
) -> Option<TriangleStreamConfig> {
    let bindable = usage.contains(wgpu::BufferUsages::STORAGE) && bytes <= limit;
    (room > 0 && bindable).then_some(TriangleStreamConfig {
        room,
        stride: VERTEX_WORDS,
    })
}

/// The stream's g-buffer pipelines and the layout of their group 1.
pub(super) struct StreamPipelines {
    /// Group 1: pairs, topology, vertex rows, vertex uniform.
    layout: wgpu::BindGroupLayout,
    /// Without the temporal targets.
    plain: wgpu::RenderPipeline,
    /// With the temporal targets.
    motion: wgpu::RenderPipeline,
    /// The group of the last frame, over the buffers it binds.
    group: Option<(Vec<wgpu::Buffer>, wgpu::BindGroup)>,
}

impl StreamPipelines {
    /// The pipelines over the g-buffer's group 0 `gbuffer` at
    /// `sample_count`.
    fn new(device: &wgpu::Device, gbuffer: &wgpu::BindGroupLayout, sample_count: u32) -> Self {
        let storage = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let uniform = wgpu::BindGroupLayoutEntry {
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            ..storage(UNIFORM_BINDING)
        };
        let entries = [
            storage(PAIRS_BINDING),
            storage(TOPOLOGY_BINDING),
            storage(VERTICES_BINDING),
            uniform,
        ];
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gbuffer stream layout"),
            entries: &entries,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gbuffer stream pipeline layout"),
            bind_group_layouts: &[Some(gbuffer), Some(&layout)],
            immediate_size: 0,
        });
        let module = gbuffer_shader_module(device, "gbuffer stream", shaders::gbuffer_vertex());
        let pipeline = |label, motion| {
            let targets = gbuffer_targets(motion);
            let desc = GbufferPipeline {
                label,
                layout: &pipeline_layout,
                vertex: (shaders::gbuffer_generated::VS_STREAM_ENTRY, &[]),
                targets: &targets,
            };
            gbuffer_render_pipeline(device, (&module, &module), &desc, sample_count)
        };
        Self {
            plain: pipeline("gbuffer stream pipeline", false),
            motion: pipeline("gbuffer motion stream pipeline", true),
            layout,
            group: None,
        }
    }

    /// The group 1 of `buffers` (pairs, topology, vertex rows, uniform in
    /// binding order), cached until one of them changes.
    fn group(
        &mut self,
        device: &wgpu::Device,
        buffers: [&wgpu::Buffer; GROUP_BUFFERS],
    ) -> wgpu::BindGroup {
        let key: Vec<wgpu::Buffer> = buffers.iter().map(|&buffer| buffer.clone()).collect();
        if let Some((_, group)) = self.group.as_ref().filter(|(cached, _)| *cached == key) {
            return group.clone();
        }
        let bindings = [
            PAIRS_BINDING,
            TOPOLOGY_BINDING,
            VERTICES_BINDING,
            UNIFORM_BINDING,
        ];
        let entries: Vec<wgpu::BindGroupEntry<'_>> = bindings
            .into_iter()
            .zip(buffers)
            .map(|(binding, buffer)| wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gbuffer stream group"),
            layout: &self.layout,
            entries: &entries,
        });
        self.group = Some((key, group.clone()));
        group
    }
}

/// What the g-buffer pass draws one frame's triangle stream with.
pub(in crate::renderer) struct StreamBatch {
    /// The stream pipelines without and with the temporal targets.
    pipelines: (wgpu::RenderPipeline, wgpu::RenderPipeline),
    /// Group 1 over the stream's pairs, the topology, the vertex rows and
    /// the uniform.
    group: wgpu::BindGroup,
    /// The stream's indices.
    indices: wgpu::Buffer,
    /// The buffer of the stream's draw record.
    draw: wgpu::Buffer,
    /// Byte offset of the record in [`Self::draw`].
    draw_offset: u64,
}

impl StreamBatch {
    /// Draws the stream with `source` (the g-buffer's group 0 over the
    /// culler's records), the temporal targets when `motion`.
    pub(in crate::renderer) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        source: &wgpu::BindGroup,
        motion: bool,
    ) {
        let (plain, with_motion) = &self.pipelines;
        rpass.set_pipeline(if motion { with_motion } else { plain });
        rpass.set_bind_group(0, source, &[]);
        rpass.set_bind_group(1, &self.group, &[]);
        rpass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        rpass.draw_indexed_indirect(&self.draw, self.draw_offset);
    }
}

impl SharedMeshlets {
    /// The stream's vertex uniform, the topology uploaded with it by the
    /// first call; [`None`] when the meshlets do not fit the stream (tried
    /// once).
    fn stream_inputs(&mut self, device: &wgpu::Device) -> Option<&wgpu::Buffer> {
        let (geometry, set) = (&mut self.geometry, &self.set);
        self.stream_uniform
            .get_or_insert_with(|| {
                geometry.upload_topology(device, set).then_some(())?;
                let vertices_at = geometry.topology.as_ref()?.at.1;
                let uniform = wgpu::util::DeviceExt::create_buffer_init(
                    device,
                    &wgpu::util::BufferInitDescriptor {
                        label: Some("gbuffer stream uniform"),
                        contents: bytemuck::cast_slice(&[vertices_at, 0, 0, 0]),
                        usage: wgpu::BufferUsages::UNIFORM,
                    },
                );
                Some(uniform)
            })
            .as_ref()
    }
}

impl MeshletDraw {
    /// The stream's configuration for this frame, its topology uploaded
    /// and its pipelines built (over the g-buffer's group 0 `gbuffer` at
    /// `sample_count`) on the first frame with it on; [`None`] when it is
    /// off or cannot run (see the module docs).
    pub(super) fn stage_stream(
        &mut self,
        device: &wgpu::Device,
        (gbuffer, sample_count): (&wgpu::BindGroupLayout, u32),
    ) -> Option<TriangleStreamConfig> {
        let shared = self.shared.as_mut()?;
        let vertices = (shared.vertices.usage(), shared.vertices.size());
        let limit = device.limits().max_storage_buffer_binding_size;
        let config = stream_config(self.stream_room, vertices, limit)?;
        shared.stream_inputs(device)?;
        self.stream_pipelines
            .get_or_insert_with(|| StreamPipelines::new(device, gbuffer, sample_count));
        Some(config)
    }

    /// The batch drawing `draw`, the stream the culling recorded; [`None`]
    /// without the stream's pipelines or inputs.
    pub(super) fn stream_batch(
        pipelines: Option<&mut StreamPipelines>,
        shared: &SharedMeshlets,
        (device, draw): (&wgpu::Device, StreamDraw<'_>),
    ) -> Option<StreamBatch> {
        let pipelines = pipelines?;
        let topology = &shared.geometry.topology.as_ref()?.buffer;
        let uniform = shared.stream_uniform.as_ref()?.as_ref()?;
        let buffers = [draw.pairs, topology, &shared.vertices, uniform];
        Some(StreamBatch {
            group: pipelines.group(device, buffers),
            pipelines: (pipelines.plain.clone(), pipelines.motion.clone()),
            indices: draw.indices.clone(),
            draw: draw.draw.clone(),
            draw_offset: draw.draw_offset,
        })
    }
}

impl Renderer3D {
    /// Opt-in switch for the meshlet triangle stream (#235, see the
    /// `meshlet_draw::stream` module): with the meshlet culling on
    /// ([`set_meshlet_culling`](Self::set_meshlet_culling)), the kept
    /// meshlets' triangles that can produce a fragment — in the frustum,
    /// facing the eye where the pipelines cull back faces, covering a pixel
    /// centre of a single-sample g-buffer — are drawn as one stream of up
    /// to `room` meshlets, the rest through the meshlets' lists as without
    /// it. `0` (the default) turns it off and frees its pipelines.
    ///
    /// The room costs 776 bytes per meshlet whether used or not; pick it
    /// near the kept meshlets of a typical frame
    /// ([`meshlet_stats`](Self::meshlet_stats)).
    // qual:api — public opt-in; the frame A/B (separate crate root) and the pixel gates switch it.
    pub fn set_meshlet_triangle_stream(&self, room: u32) {
        let mut state = self.meshlet_state();
        state.stream_room = room;
        if room == 0 {
            state.stream_pipelines = None;
        }
    }

    /// Forgets the stream's pipelines (built over the g-buffer's layout of
    /// a resize ago); the next frame with the stream on rebuilds them.
    pub(in crate::renderer) fn forget_meshlet_stream_pipelines(&self) {
        self.meshlet_state().stream_pipelines = None;
    }
}

#[cfg(test)]
mod tests {
    use super::{VERTEX_WORDS, stream_config};
    use crate::mesh::{MESH_VERTEX_USAGE, Vertex};
    use ornis_gpu_gbuffer::stream as kernel;

    /// A stream room.
    const ROOM: u32 = 64;
    /// A vertex buffer's bytes.
    const BYTES: u64 = 1024;
    /// A device's storage binding size.
    const LIMIT: u64 = 1 << 20;

    #[test]
    fn the_stream_needs_a_room_and_a_storage_vertex_buffer() {
        let config = stream_config(ROOM, (MESH_VERTEX_USAGE, BYTES), LIMIT).expect("on");
        assert_eq!((config.room, config.stride), (ROOM, VERTEX_WORDS));
        assert!(stream_config(0, (MESH_VERTEX_USAGE, BYTES), LIMIT).is_none());
        let vertex_only = wgpu::BufferUsages::VERTEX;
        assert!(stream_config(ROOM, (vertex_only, BYTES), LIMIT).is_none());
        assert!(stream_config(ROOM, (MESH_VERTEX_USAGE, LIMIT + 1), LIMIT).is_none());
    }

    #[test]
    fn the_kernel_pulls_the_vertex_layout() {
        let word = |bytes: usize| (bytes / size_of::<f32>()) as u32;
        let config = stream_config(ROOM, (MESH_VERTEX_USAGE, BYTES), LIMIT).expect("on");
        assert_eq!(config.stride, kernel::VERTEX_WORDS);
        assert_eq!(
            word(std::mem::offset_of!(Vertex, position)),
            kernel::POSITION_WORD
        );
        assert_eq!(
            word(std::mem::offset_of!(Vertex, normal)),
            kernel::NORMAL_WORD
        );
        assert_eq!(word(std::mem::offset_of!(Vertex, uv)), kernel::UV_WORD);
        assert_eq!(
            word(std::mem::offset_of!(Vertex, tangent)),
            kernel::TANGENT_WORD
        );
        assert_eq!(
            word(std::mem::offset_of!(Vertex, handedness)),
            kernel::HANDEDNESS_WORD
        );
        // The stream's index encoding and layouts, as the culling writes them.
        let meshlet_kernel = ornis_gpu_meshlet_cull::stream::MESHLET_VERTICES;
        assert_eq!(kernel::PAIR_VERTICES, meshlet_kernel);
        assert_eq!(
            kernel::PAIR_WORDS,
            ornis_gpu_meshlet_cull::stream::PAIR_WORDS
        );
        assert_eq!(
            kernel::TOPOLOGY_WORDS,
            ornis_gpu_meshlet_cull::stream::TOPOLOGY_WORDS
        );
    }
}
