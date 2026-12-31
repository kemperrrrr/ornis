//! Cross-frame GPU buffer cache for per-entity custom / skinned meshes.
//!
//! [`super::Renderer3D::stage_custom_meshes`] used to allocate a fresh
//! vertex + index buffer pair for every entry on every frame. The cache
//! keeps one pair per entity alive between frames instead:
//!
//! * contents identical to last frame — no upload at all (static index
//!   lists, GPU-skinned bind-pose rows). Contents staged from the same
//!   shared handle as last frame ([`Shared`]: the entry's `Arc` lanes or its
//!   detail levels) are known identical without comparing a byte; others
//!   are compared with the bytes last written;
//! * new contents that fit — `queue.write_buffer` into the existing buffer;
//! * new contents that do not fit — the buffer is recreated (the only path
//!   that allocates; counted by the cache allocation counter).
//!
//! Entities not staged in a frame are evicted at its end. `write_buffer`
//! lands before the commands of the next `queue.submit`, so the staged
//! meshes of one staging call must be submitted before the next call
//! rewrites the same buffers (the once-per-frame contract of the caller).
//!
//! With mesh LOD selection on, static entries also carry their detail
//! levels after the source indices, and authored levels their own rows
//! after the source rows (see [`super::custom_lod`]).

use super::custom_lod::{CustomLods, LodCache};
use crate::mesh::{Mesh, Vertex};
use crate::morph::MorphDraw;
use ornis_core::Entity;
use std::collections::HashMap;
use std::sync::Arc;
use wgpu::util::DeviceExt;

/// The shared, immutable contents a slot was filled from (#379). The slot
/// holds the clone, so the allocation outlives it and pointer identity
/// means the same bytes: an update from the same handle keeps the buffer
/// without comparing them.
#[derive(Clone)]
enum Shared {
    /// An entry's converted rows.
    Rows(Arc<[Vertex]>),
    /// An entry's triangle indices.
    Indices(Arc<[u32]>),
    /// An entry's detail levels: their index list, or their rows when
    /// they carry their own ([`CustomLods::vertices`]).
    Levels(Arc<CustomLods>),
}

impl Shared {
    /// Whether `self` and `other` are the same allocation.
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Rows(held), Self::Rows(new)) => Arc::ptr_eq(held, new),
            (Self::Indices(held), Self::Indices(new)) => Arc::ptr_eq(held, new),
            (Self::Levels(held), Self::Levels(new)) => Arc::ptr_eq(held, new),
            _ => false,
        }
    }
}

/// What one staging writes: the rows and indices, and the shared handles
/// they come from (`None`: compared by bytes).
pub(crate) struct StagedContents<'a, T> {
    rows: &'a [T],
    indices: &'a [u32],
    rows_from: Option<Shared>,
    indices_from: Option<Shared>,
}

impl<'a> StagedContents<'a, Vertex> {
    /// A CPU-drawn entry's classic rows and indices, or those of its detail
    /// levels `lods`, with the handles they come from.
    fn leveled(
        entry: &'a crate::extraction::CustomMeshEntry,
        lods: Option<&'a Arc<CustomLods>>,
    ) -> Self {
        let level_rows = lods.and_then(|lods| lods.vertices.as_deref());
        let (rows, rows_from) = match (lods, level_rows) {
            (Some(lods), Some(rows)) => (rows, Shared::Levels(Arc::clone(lods))),
            _ => (
                &entry.vertices[..],
                Shared::Rows(Arc::clone(&entry.vertices)),
            ),
        };
        let (indices, indices_from) = match lods {
            Some(lods) => (lods.indices.as_slice(), Shared::Levels(Arc::clone(lods))),
            None => (
                &entry.indices[..],
                Shared::Indices(Arc::clone(&entry.indices)),
            ),
        };
        Self {
            rows,
            indices,
            rows_from: Some(rows_from),
            indices_from: Some(indices_from),
        }
    }
}

/// One slot's new bytes and the shared handle they come from.
struct SlotContents<'a> {
    data: &'a [u8],
    from: Option<Shared>,
}

/// [`StagedContents`] as the bytes of the vertex and index slots.
struct StagedBytes<'a> {
    rows: SlotContents<'a>,
    indices: SlotContents<'a>,
}

impl<'a, T: bytemuck::Pod> StagedContents<'a, T> {
    /// The rows and indices as slot bytes, with their handles.
    fn bytes(self) -> StagedBytes<'a> {
        StagedBytes {
            rows: SlotContents {
                data: bytemuck::cast_slice(self.rows),
                from: self.rows_from,
            },
            indices: SlotContents {
                data: bytemuck::cast_slice(self.indices),
                from: self.indices_from,
            },
        }
    }
}

impl<'a, T> StagedContents<'a, T> {
    /// Contents without shared handles.
    fn plain(rows: &'a [T], indices: &'a [u32]) -> Self {
        Self {
            rows,
            indices,
            rows_from: None,
            indices_from: None,
        }
    }
}

/// Buffer counters of the custom-mesh cache (tests).
#[cfg(test)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CustomMeshBufferStats {
    /// GPU buffers created since the cache was built.
    pub(crate) allocations: u64,
    /// `queue.write_buffer` uploads into an existing buffer.
    pub(crate) writes: u64,
    /// Updates that compared bytes: their contents came from no shared
    /// handle, or from another one than last time.
    pub(crate) compares: u64,
    /// Entities currently holding a cached buffer pair.
    pub(crate) cached_entities: usize,
}

/// Which buffer of a [`Slot`] is (label + usage).
#[derive(Clone, Copy)]
enum SlotKind {
    Vertex,
    Index,
    /// The staged morph record words (`STORAGE`).
    MorphRecord,
    /// Morphed rows written by the morph compute pre-pass: `VERTEX` for the
    /// draw, `STORAGE` for the compute write.
    MorphedVertex,
}

impl SlotKind {
    fn label(self) -> &'static str {
        match self {
            Self::Vertex => "custom_mesh_vb",
            Self::Index => "custom_mesh_ib",
            Self::MorphRecord => "custom_mesh_morph_record",
            Self::MorphedVertex => "custom_mesh_morphed_vb",
        }
    }

    fn usage(self) -> wgpu::BufferUsages {
        match self {
            // `STORAGE` on the base rows too: the morph pre-pass reads them
            // (see `crate::morph`). Classic draws still bind them as `VERTEX`.
            Self::Vertex => wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
            // `STORAGE` too: the triangle culling of #235 reads the source
            // indices (see `renderer::triangle_cull`).
            Self::Index => wgpu::BufferUsages::INDEX | wgpu::BufferUsages::STORAGE,
            Self::MorphRecord => wgpu::BufferUsages::STORAGE,
            Self::MorphedVertex => wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
        }
    }
}

/// Allocation / upload counters.
#[derive(Default)]
struct Counters {
    allocations: u64,
    writes: u64,
    compares: u64,
}

/// One GPU buffer plus the bytes last written to it and the shared handle
/// they came from.
struct Slot {
    kind: SlotKind,
    buffer: wgpu::Buffer,
    capacity: u64,
    bytes: Vec<u8>,
    from: Option<Shared>,
}

impl Slot {
    fn create(device: &wgpu::Device, kind: SlotKind, data: &[u8], counters: &mut Counters) -> Self {
        counters.allocations += 1;
        Self {
            kind,
            buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(kind.label()),
                contents: data,
                usage: kind.usage() | wgpu::BufferUsages::COPY_DST,
            }),
            capacity: data.len() as u64,
            bytes: data.to_vec(),
            from: None,
        }
    }

    /// Creates an empty buffer of `size` bytes (contents are GPU-written).
    fn create_with_size(
        device: &wgpu::Device,
        kind: SlotKind,
        size: u64,
        counters: &mut Counters,
    ) -> Self {
        counters.allocations += 1;
        Self {
            kind,
            buffer: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(kind.label()),
                size: size.max(4),
                usage: kind.usage() | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            capacity: size.max(4),
            bytes: Vec::new(),
            from: None,
        }
    }

    /// A slot holding `contents`, remembering their handle.
    fn filled(
        device: &wgpu::Device,
        kind: SlotKind,
        contents: &SlotContents<'_>,
        counters: &mut Counters,
    ) -> Self {
        let mut slot = Self::create(device, kind, contents.data, counters);
        slot.from.clone_from(&contents.from);
        slot
    }

    /// Unchanged — nothing; fits — `write_buffer`; grew — recreate.
    fn update(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        contents: &SlotContents<'_>,
        counters: &mut Counters,
    ) {
        // The same handle as last time: the same bytes, known without
        // comparing them.
        let held = self
            .from
            .as_ref()
            .zip(contents.from.as_ref())
            .is_some_and(|(held, new)| held.same(new));
        let action = if held {
            SlotAction::Keep
        } else {
            counters.compares += 1;
            self.plan(contents.data)
        };
        action.apply(self, device, queue, contents.data, counters);
        self.from.clone_from(&contents.from);
    }

    /// Decides what an update with `data` needs; pure, touches no GPU state.
    fn plan(&self, data: &[u8]) -> SlotAction {
        if self.bytes == data {
            SlotAction::Keep
        } else if data.len() as u64 <= self.capacity {
            SlotAction::Write
        } else {
            SlotAction::Recreate
        }
    }

    fn write(&mut self, queue: &wgpu::Queue, data: &[u8], counters: &mut Counters) {
        queue.write_buffer(&self.buffer, 0, data);
        counters.writes += 1;
        self.bytes.clear();
        self.bytes.extend_from_slice(data);
    }
}

#[derive(Clone, Copy)]
enum SlotAction {
    Keep,
    Write,
    Recreate,
}

impl SlotAction {
    fn apply(
        self,
        slot: &mut Slot,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        data: &[u8],
        counters: &mut Counters,
    ) {
        match self {
            Self::Keep => {}
            Self::Write => slot.write(queue, data, counters),
            Self::Recreate => *slot = Slot::create(device, slot.kind, data, counters),
        }
    }
}

struct CachedMesh {
    vertex: Slot,
    index: Slot,
    /// Morph pre-pass buffers, present only for entries with active morphs.
    morph: Option<MorphSlot>,
    seen_frame: u64,
}

/// One entry's staged buffers: the mesh to draw plus the optional pre-pass.
pub(crate) struct StagedEntry {
    /// Buffers the draw binds (the morphed slot when `morph` is set).
    pub(crate) mesh: Mesh,
    /// Morph pre-pass of this entry, recorded once per frame before any pass
    /// reads [`StagedEntry::mesh`].
    pub(crate) morph: Option<MorphDraw>,
}

/// Row geometry of one pre-pass dispatch: how many rows, how wide.
///
/// Grouped so the staging call keeps its argument count: the vertex count comes
/// from the rows being staged, the width from the row layout they were built
/// with.
#[derive(Clone, Copy)]
struct MorphLayout {
    /// Rows to morph (the dispatch size).
    vertex_count: u32,
    /// Row width in words ([`crate::morph::VERTEX_WORDS`] or
    /// [`crate::morph::SKINNED_VERTEX_WORDS`]).
    words: u32,
}

/// Buffers of one entity's morph pre-pass, cached across frames.
struct MorphSlot {
    /// The staged `morph` record words (`STORAGE`).
    record: Slot,
    /// The morphed output rows (`VERTEX|STORAGE`).
    out: Slot,
    /// The dispatch params (`UNIFORM`), rewritten every frame.
    params: wgpu::Buffer,
    /// Row count the output buffer was allocated for.
    vertex_count: u32,
    /// Row width in words.
    words: u32,
}

/// Per-entity buffer cache; lives behind a lock on the renderer.
#[derive(Default)]
pub(crate) struct CustomMeshCache {
    meshes: HashMap<Entity, CachedMesh>,
    frame: u64,
    counters: Counters,
    /// Detail levels of the static entries (#126).
    lods: LodCache,
    /// Whether this staging pass gives static entries their levels.
    generate_lods: bool,
}

impl CustomMeshCache {
    /// Starts a staging pass (one per frame); `generate_lods` (mesh LOD
    /// selection on) stages static entries with their detail levels.
    pub(crate) fn begin_frame(&mut self, generate_lods: bool) {
        self.frame += 1;
        self.generate_lods = generate_lods;
    }

    /// Drops the buffers and levels of entities not staged since
    /// [`Self::begin_frame`], returning the evicted entities (the
    /// animated DAG registrations share this lifetime, see
    /// `stage_custom_meshes_at`).
    pub(crate) fn end_frame(&mut self) -> Vec<Entity> {
        let frame = self.frame;
        let mut evicted = Vec::new();
        self.meshes.retain(|entity, m| {
            let keep = m.seen_frame == frame;
            if !keep {
                evicted.push(*entity);
            }
            keep
        });
        self.lods.end_frame(frame);
        evicted
    }

    /// Color level of the staged `entry` in `view` (see
    /// [`LodCache::select`]).
    pub(crate) fn select_lod(
        &mut self,
        view: Option<&crate::lod::LodView>,
        entry: &super::StagedCustomMesh,
    ) -> u8 {
        self.lods
            .select(view, entry.entity, &entry.mesh, &entry.instance)
    }

    /// Current counters.
    #[cfg(test)]
    pub(crate) fn stats(&self) -> CustomMeshBufferStats {
        CustomMeshBufferStats {
            allocations: self.counters.allocations,
            writes: self.counters.writes,
            compares: self.counters.compares,
            cached_entities: self.meshes.len(),
        }
    }

    /// Stages `entry`'s rows: interleaved skinned rows when `gpu_draw`,
    /// classic rows otherwise. `None` when a GPU entry has no interleaved
    /// rows; `Some(Err)` when the rows fail the `upload_*` validation
    /// (nothing is cached then).
    ///
    /// A static classic entry staged with levels gets an index buffer
    /// holding them after its source indices (authored levels also their
    /// rows after the source rows), and a mesh carrying them
    /// ([`super::custom_lod::CustomLods::apply`]).
    ///
    /// The returned mesh is what the draw binds. For an entry with active
    /// morphs the bind-pose rows are kept in the cache as the pre-pass input
    /// and the mesh's `vertex_buffer` is the morphed output slot, which
    /// `Renderer3D::render_morph_prepass` fills at record time (one pass per
    /// frame, before the colour and depth passes read it). Entries without
    /// active morphs keep the ordinary path untouched.
    pub(crate) fn stage_entry(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entry: &crate::extraction::CustomMeshEntry,
        gpu_draw: bool,
        morph: Option<&crate::morph::StagedMorph>,
    ) -> Option<Result<StagedEntry, crate::mesh_upload::UploadError>> {
        let indices = &entry.indices;
        if !gpu_draw {
            let leveled = !matches!(entry.lod, crate::extraction::CustomLod::Off);
            let lods = if self.generate_lods && leveled {
                self.lods.lods(self.frame, entry)
            } else {
                None
            };
            // Generated levels index only rows the source indexes
            // (`generate_lod_chain`), and authored ones were validated by
            // their conversion, so the source alone is validated: per-frame
            // staging scans no more indices than without levels.
            return Some(
                super::meshes::validate_rows(entry.vertices.len(), indices).map(|()| {
                    let contents = StagedContents::leveled(entry, lods.as_ref());
                    let mut staged = self.stage(
                        device,
                        queue,
                        entry.entity,
                        contents,
                        morph,
                        crate::morph::VERTEX_WORDS,
                    );
                    if let Some(lods) = &lods {
                        lods.apply(&mut staged.mesh);
                    }
                    staged
                }),
            );
        }
        let rows = entry.skinned_gpu_vertices()?;
        Some(super::meshes::validate_rows(rows.len(), indices).map(|()| {
            let mut contents = StagedContents::plain(&rows[..], indices);
            contents.indices_from = Some(Shared::Indices(Arc::clone(indices)));
            self.stage(
                device,
                queue,
                entry.entity,
                contents,
                morph,
                crate::morph::SKINNED_VERTEX_WORDS,
            )
        }))
    }

    /// Returns an entry's cached buffers holding the rows and indices of
    /// `contents` (already validated by the caller). A second request for
    /// the same entity within one frame gets fresh, uncached buffers so it
    /// cannot overwrite the first one before submit.
    ///
    /// `morph` is the entry's staged record and `words` its row width. With a
    /// record, the returned [`StagedEntry::morph`] carries the pre-pass
    /// buffers and [`StagedEntry::mesh`] binds the morphed output slot, which
    /// the pre-pass fills at record time; without one the mesh binds the base
    /// rows and nothing extra is allocated.
    pub(crate) fn stage<T: bytemuck::Pod>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entity: Entity,
        contents: StagedContents<'_, T>,
        morph: Option<&crate::morph::StagedMorph>,
        words: u32,
    ) -> StagedEntry {
        let vertex_count = contents.rows.len() as u32;
        let num_indices = contents.indices.len() as u32;
        let bytes = contents.bytes();
        let frame = self.frame;
        let counters = &mut self.counters;
        let cached = match self.meshes.get_mut(&entity) {
            Some(m) if m.seen_frame == frame => None,
            Some(m) => {
                m.seen_frame = frame;
                m.vertex.update(device, queue, &bytes.rows, counters);
                m.index.update(device, queue, &bytes.indices, counters);
                Some(&mut *m)
            }
            None => {
                let m = CachedMesh {
                    vertex: Slot::filled(device, SlotKind::Vertex, &bytes.rows, counters),
                    index: Slot::filled(device, SlotKind::Index, &bytes.indices, counters),
                    morph: None,
                    seen_frame: frame,
                };
                Some(self.meshes.entry(entity).or_insert(m))
            }
        };
        let (base_buffer, index_buffer, mesh_slot) = match cached {
            Some(m) => (m.vertex.buffer.clone(), m.index.buffer.clone(), Some(m)),
            None => (
                Slot::create(device, SlotKind::Vertex, bytes.rows.data, counters).buffer,
                Slot::create(device, SlotKind::Index, bytes.indices.data, counters).buffer,
                None,
            ),
        };
        let morph_draw = match (morph, mesh_slot) {
            (Some(record), Some(mesh)) => {
                if mesh.morph.is_none() {
                    mesh.morph = Some(MorphSlot::create(
                        device,
                        bytemuck::cast_slice(&record.words),
                        MorphLayout {
                            vertex_count,
                            words,
                        },
                        counters,
                    ));
                }
                mesh.morph.as_mut().map(|slot| {
                    slot.prepare(
                        device,
                        queue,
                        record,
                        MorphLayout {
                            vertex_count,
                            words,
                        },
                        &base_buffer,
                        counters,
                    )
                })
            }
            _ => None,
        };
        let vertex_buffer = match &morph_draw {
            Some(draw) => draw.out.clone(),
            None => base_buffer,
        };
        StagedEntry {
            mesh: Mesh {
                vertex_buffer,
                index_buffer,
                num_indices,
                vertex_count,
                // Never in the culled shared batch (#337): unbounded.
                bounding_radius: f32::INFINITY,
                lods: Vec::new(),
            },
            morph: morph_draw,
        }
    }
}

impl MorphSlot {
    /// Creates the record, params and output buffers of one morphing entry.
    fn create(
        device: &wgpu::Device,
        record_bytes: &[u8],
        layout: MorphLayout,
        counters: &mut Counters,
    ) -> Self {
        Self {
            record: Slot::create(device, SlotKind::MorphRecord, record_bytes, counters),
            out: Slot::create_with_size(
                device,
                SlotKind::MorphedVertex,
                (layout.vertex_count as u64) * (layout.words as u64) * 4,
                counters,
            ),
            params: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("custom_mesh_morph_params"),
                size: std::mem::size_of::<crate::morph::MorphParams>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            vertex_count: layout.vertex_count,
            words: layout.words,
        }
    }

    /// Uploads the record and params, resizing the output rows when needed.
    ///
    /// Every morphing entry owns its output slot, so the pre-pass needs no
    /// per-instance offsets and one entity's weights can never land on
    /// another's rows.
    fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        record: &crate::morph::StagedMorph,
        layout: MorphLayout,
        base: &wgpu::Buffer,
        counters: &mut Counters,
    ) -> MorphDraw {
        let record_words = SlotContents {
            data: bytemuck::cast_slice(&record.words),
            from: None,
        };
        self.record.update(device, queue, &record_words, counters);
        let output_bytes = (layout.vertex_count as u64) * (layout.words as u64) * 4;
        if self.vertex_count != layout.vertex_count || self.words != layout.words {
            self.out = Slot::create_with_size(
                device,
                SlotKind::MorphedVertex,
                output_bytes.max(4),
                counters,
            );
            self.vertex_count = layout.vertex_count;
            self.words = layout.words;
        }
        let params = crate::morph::MorphParams {
            vertex_count: layout.vertex_count,
            rec: record.offset,
            words_per_vertex: layout.words,
            _pad: 0,
        };
        queue.write_buffer(&self.params, 0, bytemuck::bytes_of(&params));
        MorphDraw {
            base: base.clone(),
            record: self.record.buffer.clone(),
            params: self.params.clone(),
            out: self.out.buffer.clone(),
            vertex_count: layout.vertex_count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRI: [u32; 3] = [0, 1, 2];

    fn rows(value: f32, count: usize) -> Vec<[f32; 4]> {
        vec![[value; 4]; count]
    }

    fn frame(
        cache: &mut CustomMeshCache,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        meshes: &[(Entity, &[[f32; 4]])],
    ) -> Vec<Mesh> {
        cache.begin_frame(false);
        let staged = meshes
            .iter()
            .map(|(entity, bytes)| {
                cache
                    .stage(
                        device,
                        queue,
                        *entity,
                        StagedContents::plain(bytes, &TRI),
                        None,
                        crate::morph::VERTEX_WORDS,
                    )
                    .mesh
            })
            .collect();
        cache.end_frame();
        queue.submit([]);
        staged
    }

    #[test]
    fn repeated_staging_reuses_buffers_and_allocations_stay_flat() {
        let Some((device, queue)) = super::super::test_util::try_device() else {
            return;
        };
        let mut cache = CustomMeshCache::default();
        let entity = Entity::new(7);
        let bind = rows(1.0, 3);
        let first = frame(&mut cache, &device, &queue, &[(entity, &bind)]);
        assert_eq!(cache.stats().allocations, 2);
        for _ in 0..10 {
            let again = frame(&mut cache, &device, &queue, &[(entity, &bind)]);
            assert_eq!(again[0].vertex_buffer, first[0].vertex_buffer);
            assert_eq!(again[0].index_buffer, first[0].index_buffer);
        }
        // Unchanged contents: no allocation and no upload.
        assert_eq!(cache.stats().allocations, 2);
        assert_eq!(cache.stats().writes, 0);

        // Same-size new vertices (CPU skin): write_buffer, indices untouched.
        let posed = frame(&mut cache, &device, &queue, &[(entity, &rows(2.0, 3))]);
        assert_eq!(posed[0].vertex_buffer, first[0].vertex_buffer);
        assert_eq!(cache.stats().allocations, 2);
        assert_eq!(cache.stats().writes, 1);

        // Growth reallocates only the grown buffer.
        let grown = frame(&mut cache, &device, &queue, &[(entity, &rows(2.0, 6))]);
        assert_ne!(grown[0].vertex_buffer, first[0].vertex_buffer);
        assert_eq!(grown[0].index_buffer, first[0].index_buffer);
        assert_eq!(cache.stats().allocations, 3);
        assert_eq!(grown[0].vertex_count, 6);
    }

    #[test]
    fn absent_entities_are_evicted_and_duplicates_get_own_buffers() {
        let Some((device, queue)) = super::super::test_util::try_device() else {
            return;
        };
        let mut cache = CustomMeshCache::default();
        let (a, b) = (Entity::new(1), Entity::new(2));
        let bytes = rows(1.0, 3);
        frame(&mut cache, &device, &queue, &[(a, &bytes), (b, &bytes)]);
        assert_eq!(cache.stats().cached_entities, 2);
        frame(&mut cache, &device, &queue, &[(a, &bytes)]);
        assert_eq!(cache.stats().cached_entities, 1);

        let dup = frame(&mut cache, &device, &queue, &[(a, &bytes), (a, &bytes)]);
        assert_ne!(dup[0].vertex_buffer, dup[1].vertex_buffer);
        assert_eq!(cache.stats().cached_entities, 1);
    }
}
