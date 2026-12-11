//! Detail levels of static custom meshes (#126, step 3).
//!
//! Custom meshes (loaded `.glb` primitives, sculpted soups) never join the
//! culled shared batch, so their levels are chosen per draw on the CPU.
//! [`LodCache`] lives in the per-entity GPU buffer cache: when mesh LOD
//! selection is on, the first staging of a static entry simplifies its
//! rows once ([`ornis_assets::mesh_lod::generate_lod_chain`]): inline
//! within a per-frame budget, a heavy mesh on a background thread while its
//! entries draw level 0 ([`build`]). Later frames reuse the levels while
//! the entry's rows and indices stay the same, and entries with identical
//! contents share one build. The staged index buffer
//! then holds every level back to back ([`CustomLods::indices`]), with the
//! source list first, so a draw of `0..num_indices` still draws level 0.
//! The shadow views draw the [`ShadowLod`](crate::ShadowLod) level of the
//! entry's color level (#373).
//!
//! An entry with authored levels ([`CustomLod::Authored`], glTF
//! `MSFT_lod`) gets those instead of generated ones. They are separate
//! soups, so each level's converted rows follow the source rows in the
//! staged vertex buffer ([`CustomLods::vertices`]) and its range draws with
//! that offset as `base_vertex`; the first three valid levels are kept, and
//! an entry none of whose levels converts falls back to generation.
//!
//! [`custom_level`] picks the level of one staged entry with the same
//! [`LodView::level`] the shared batch uses — the products the GPU culling
//! kernel evaluates — over a bounding sphere at the instance origin, and the
//! cache keeps each entity's last level as its hysteresis state.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Weak};

use ornis_assets::mesh_lod::{MAX_GENERATED_LEVELS, generate_lod_chain};
use ornis_core::Entity;

use crate::extraction::{CustomLod, CustomMeshEntry, instance_sphere};
use crate::lod::{LodView, MAX_LOD_LEVELS};
use crate::mesh::{LodLevel, Mesh, Vertex, vertex_radius};
use crate::renderer::{InstanceData, StagedCustomMesh};

// The source level plus the generated ones fit the levels a draw selects.
const _: () = assert!(MAX_GENERATED_LEVELS < MAX_LOD_LEVELS);

/// The levels of one custom mesh: the source indices and every generated
/// level back to back, their ranges, and the radius selection measures the
/// mesh with.
#[derive(Debug)]
pub(crate) struct CustomLods {
    /// Every level's indices, the source list first; all of them index the
    /// entry's rows.
    pub(crate) indices: Vec<u32>,
    /// Index range of each level in [`Self::indices`] (base vertex 0).
    pub(crate) levels: Vec<LodLevel>,
    /// Largest distance of a row from the object origin.
    pub(crate) radius: f32,
    /// Rows to stage instead of the entry's: its own rows, then each
    /// authored level's (`None` for generated levels, which index the
    /// entry's rows).
    pub(crate) vertices: Option<Vec<Vertex>>,
}

impl CustomLods {
    /// The levels of the rows `vertices` and `indices` with level source
    /// `lod`: the authored ones when any converts, else generated.
    fn of(vertices: &[Vertex], indices: &[u32], lod: &CustomLod) -> Self {
        let authored = match lod {
            CustomLod::Authored(lods) => authored::levels(vertices, indices, lods),
            CustomLod::Off | CustomLod::Generate => None,
        };
        authored.unwrap_or_else(|| Self::generate(vertices, indices))
    }

    /// The source alone: no levels ([`Self::apply`] leaves the mesh as is).
    fn unleveled(vertices: &[Vertex], indices: &[u32]) -> Self {
        Self {
            indices: indices.to_vec(),
            levels: vec![LodLevel {
                first_index: 0,
                index_count: u32::try_from(indices.len()).unwrap_or(u32::MAX),
                base_vertex: 0,
            }],
            radius: vertex_radius(vertices),
            vertices: None,
        }
    }

    /// Simplifies `indices` over the positions of `vertices`.
    fn generate(vertices: &[Vertex], indices: &[u32]) -> Self {
        let positions: Vec<_> = vertices.iter().map(|vertex| vertex.position).collect();
        let chain = generate_lod_chain(&positions, indices);
        let levels = chain
            .levels
            .iter()
            .map(|range| LodLevel {
                first_index: range.start,
                index_count: range.end - range.start,
                base_vertex: 0,
            })
            .collect();
        Self {
            indices: chain.indices,
            levels,
            radius: vertex_radius(vertices),
            vertices: None,
        }
    }

    /// Gives the staged `mesh`, whose index buffer holds [`Self::indices`],
    /// its levels: level 0 as `num_indices`, every level in `lods`, and the
    /// radius. A mesh the simplifier could not reduce keeps no levels and
    /// stays unbounded.
    pub(crate) fn apply(&self, mesh: &mut Mesh) {
        if self.levels.len() < 2 {
            return;
        }
        mesh.num_indices = self.levels[0].index_count;
        mesh.lods.clone_from(&self.levels);
        mesh.bounding_radius = self.radius;
    }
}

/// The contents one entity's levels were built from, their key, the levels
/// (`None` while a background build runs), and the level its latest color
/// draw used.
struct Source {
    vertices: Arc<[Vertex]>,
    indices: Arc<[u32]>,
    lod: CustomLod,
    key: ContentKey,
    lods: Option<Arc<CustomLods>>,
    /// Hysteresis state of [`custom_level`].
    level: u8,
    /// Staging frame that last asked for these levels.
    seen: u64,
}

impl Source {
    /// Whether `entry` still holds the rows and indices of this source.
    fn holds(&self, entry: &CustomMeshEntry) -> bool {
        let indices = Arc::ptr_eq(&self.indices, &entry.indices) || *self.indices == *entry.indices;
        let vertices = Arc::ptr_eq(&self.vertices, &entry.vertices)
            || bytemuck::cast_slice::<Vertex, u8>(&self.vertices)
                == bytemuck::cast_slice::<Vertex, u8>(&entry.vertices);
        indices && vertices && same_lod(&self.lod, &entry.lod)
    }
}

/// Whether two entries' level sources match: the same kind, and for
/// authored levels the same handle or equal levels.
fn same_lod(held: &CustomLod, entry: &CustomLod) -> bool {
    match (held, entry) {
        (CustomLod::Authored(held), CustomLod::Authored(entry)) => {
            held.same(entry) || held == entry
        }
        (held, entry) => std::mem::discriminant(held) == std::mem::discriminant(entry),
    }
}

/// Identity of a mesh's contents: a hash of its rows, indices, and level
/// source plus both lengths, so a hash collision cannot hand a mesh levels
/// that index past its rows. Hits are not confirmed byte by byte: a 64-bit
/// collision would draw another mesh's level shapes, accepted as about as
/// likely as a memory error.
type ContentKey = (u64, usize, usize);

fn content_key(entry: &CustomMeshEntry) -> ContentKey {
    let (vertices, indices) = (&entry.vertices, &entry.indices);
    let mut hasher = DefaultHasher::new();
    bytemuck::cast_slice::<Vertex, u8>(vertices).hash(&mut hasher);
    indices.hash(&mut hasher);
    std::mem::discriminant(&entry.lod).hash(&mut hasher);
    if let CustomLod::Authored(lods) = &entry.lod {
        authored::hash(lods, &mut hasher);
    }
    (hasher.finish(), vertices.len(), indices.len())
}

/// Levels of the static custom entries, per entity and shared by content
/// (see the module docs), and the builds that make them ([`build`]).
#[derive(Default)]
pub(crate) struct LodCache {
    by_entity: HashMap<Entity, Source>,
    by_content: HashMap<ContentKey, Weak<CustomLods>>,
    builds: build::Builds,
    /// Level builds (generated or authored) finished since the cache was
    /// built (tests).
    generated: u64,
}

impl LodCache {
    /// The levels of `entry` in staging frame `frame`: the entity's own
    /// while its contents are unchanged, else those of an entry with the
    /// same contents, else a fresh build; `None` while that build runs in
    /// the background (the entry draws level 0 meanwhile). A changed mesh
    /// restarts its hysteresis at level 0.
    pub(crate) fn lods(&mut self, frame: u64, entry: &CustomMeshEntry) -> Option<Arc<CustomLods>> {
        let key = match self.by_entity.get_mut(&entry.entity) {
            Some(source) if source.holds(entry) => {
                source.seen = frame;
                if let Some(lods) = &source.lods {
                    return Some(Arc::clone(lods));
                }
                source.key
            }
            _ => content_key(entry),
        };
        let lods = self.shared_or_built(frame, key, entry);
        let source = Source {
            vertices: Arc::clone(&entry.vertices),
            indices: Arc::clone(&entry.indices),
            lod: entry.lod.clone(),
            key,
            lods: lods.clone(),
            level: 0,
            seen: frame,
        };
        self.by_entity.insert(entry.entity, source);
        lods
    }

    /// The levels of contents `key`: shared when another entry holds them,
    /// else requested from the builds.
    fn shared_or_built(
        &mut self,
        frame: u64,
        key: ContentKey,
        entry: &CustomMeshEntry,
    ) -> Option<Arc<CustomLods>> {
        if let Some(lods) = self.by_content.get(&key).and_then(Weak::upgrade) {
            return Some(lods);
        }
        let lods = Arc::new(self.builds.request(frame, key, entry)?);
        self.generated += 1;
        self.by_content.insert(key, Arc::downgrade(&lods));
        Some(lods)
    }

    /// Drops the levels no entry asked for in staging frame `frame`; with
    /// selection off nothing asks, so the cache empties.
    pub(crate) fn end_frame(&mut self, frame: u64) {
        self.by_entity.retain(|_, source| source.seen == frame);
        self.by_content.retain(|_, lods| lods.strong_count() > 0);
        self.builds.end_frame(frame);
    }

    /// Picks the color level of `mesh` drawn with `instance` by `entity`
    /// (see [`custom_level`]) and keeps it as the entity's hysteresis
    /// state. Entities without generated levels draw level 0.
    pub(crate) fn select(
        &mut self,
        view: Option<&LodView>,
        entity: Entity,
        mesh: &Mesh,
        instance: &InstanceData,
    ) -> u8 {
        let Some(source) = self.by_entity.get_mut(&entity) else {
            return 0;
        };
        let levels = mesh.lods.len();
        source.level = custom_level(view, levels, mesh.bounding_radius, instance, source.level);
        source.level
    }

    /// Level builds since the cache was built.
    #[cfg(test)]
    pub(crate) fn generated(&self) -> u64 {
        self.generated
    }
}

/// Level of a custom mesh with `levels` detail levels and vertex `radius`
/// (around its origin), drawn with `instance`, that drew with level
/// `previous` last frame: [`LodView::level`] over the sphere at the
/// instance origin whose radius is `radius` times the longest model axis
/// (the shared batch's `instance_sphere` scaled by the mesh), capped at the
/// coarsest level. Level 0 without a view (selection off, an orthographic
/// camera) or with fewer than two levels.
pub(crate) fn custom_level(
    view: Option<&LodView>,
    levels: usize,
    radius: f32,
    instance: &InstanceData,
    previous: u8,
) -> u8 {
    let Some(view) = view.filter(|_| levels > 1) else {
        return 0;
    };
    let (center, scale) = instance_sphere(instance);
    let top = (levels.min(view.levels()) - 1) as u8;
    view.level(center, radius * scale, previous).min(top)
}

impl super::Renderer3D {
    /// Picks the color level of every staged custom mesh of the view
    /// `view_proj` (#126, step 3), into [`StagedCustomMesh::lod`].
    ///
    /// With [`Self::set_lod_selection`] on, [`Self::stage_custom_meshes`]
    /// stages each static entry (skinned entries never) with its levels,
    /// authored (glTF `MSFT_lod`) or generated, built once per mesh
    /// contents, and this
    /// chooses one per entry with the shared batch's boundaries and
    /// hysteresis ([`LodView::level`] over the bounding sphere at the
    /// instance origin: the mesh radius times the longest model axis); each
    /// entity's last level is its hysteresis state. The g-buffer and forward draws of the entries then draw that
    /// level's index range ([`CustomGbufferDraw::color_level`]), the shadow
    /// views its [`Self::set_shadow_lod`]
    /// mapping ([`CustomGbufferDraw::shadow_level`], #373). Selection off, an
    /// orthographic `view_proj`, or
    /// an entry without levels leaves level 0.
    ///
    /// Call once per frame after [`Self::stage_custom_meshes`] and before
    /// [`custom_draw_items`](super::custom_draw_items).
    ///
    /// [`CustomGbufferDraw::color_level`]: super::CustomGbufferDraw::color_level
    /// [`CustomGbufferDraw::shadow_level`]: super::CustomGbufferDraw::shadow_level
    pub fn select_custom_lods(&self, view_proj: &glam::Mat4, staged: &mut [StagedCustomMesh]) {
        let view = LodView::of(self.lod_selection(), view_proj);
        let mut cache = super::write_lock(&self.custom_mesh_cache);
        for entry in staged {
            entry.lod = cache.select_lod(view.as_ref(), entry);
        }
    }
}

#[path = "custom_lod/authored.rs"]
mod authored;

#[path = "custom_lod/build.rs"]
mod build;

#[cfg(test)]
#[path = "custom_lod/tests.rs"]
mod tests;
