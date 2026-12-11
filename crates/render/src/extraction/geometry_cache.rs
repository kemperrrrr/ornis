//! Cross-frame cache of converted custom-mesh geometry, for textured and
//! plain extraction alike.
//!
//! A static mesh keeps its vertices, indices and morph targets after the first
//! conversion. The next frame reuses them and still rebuilds the instance
//! matrix and the morph stage from the current pose and weights. Reused lanes
//! are the same allocations, which lets the renderer's staging recognize
//! unchanged contents by handle (#379).

use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

use ornis_animation::MorphTarget;
use ornis_animation::MorphTargets;
use ornis_assets::scene::MeshAttributes;
use ornis_assets::scene::MeshDesc;
use ornis_core::ComponentChanges;
use ornis_core::Entity;
use ornis_core::SmartStore;

use super::ExtractionStats;
use super::TexturedFallbackReason;
use super::UseMeshAttributes;
use super::note_textured_fallback;
use crate::mesh::Vertex;

/// Borrowed soup handed to [`TexturedGeometryCache::store`].
pub(super) struct StoredSoup<'a> {
    /// Converted vertices, shared with the frame output.
    pub vertices: &'a Arc<[Vertex]>,
    /// Triangle indices, shared with the frame output.
    pub indices: &'a Arc<[u32]>,
    /// Morph targets aligned with those vertices, shared with the frame
    /// output.
    pub morph_targets: &'a Arc<[MorphTarget]>,
    /// Why the source mesh was drawn, when the textured view was not used.
    pub fallback: Option<TexturedFallbackReason>,
    /// Whether material maps were bound when this soup was converted.
    ///
    /// The split view is selected only while maps are present, so a later
    /// add or remove must miss the cache.
    pub had_images: bool,
}

/// Converted geometry lanes shared between the cache and one frame entry.
pub(super) struct SharedSoup {
    /// Converted vertices.
    pub vertices: Arc<[Vertex]>,
    /// Triangle indices.
    pub indices: Arc<[u32]>,
    /// Morph targets aligned with those vertices.
    pub morph_targets: Arc<[MorphTarget]>,
}

/// Converted geometry of one static custom mesh.
#[derive(Clone, Debug)]
struct CachedTexturedSoup {
    vertices: Arc<[Vertex]>,
    indices: Arc<[u32]>,
    morph_targets: Arc<[MorphTarget]>,
    fallback: Option<TexturedFallbackReason>,
    had_images: bool,
}

/// Geometry reused across frames, keyed by entity (the name predates the
/// plain path, [`super::extract_render_data_cached`]).
///
/// The first frame after change tracking starts rebuilds every entry. Later
/// frames rebuild an entity only when its mesh, imported attributes, morph
/// deltas, or the presence of material maps change. Morph deltas come from a
/// cold lane and are detected through its change log, so unchanged deltas
/// cost nothing per frame. Pose edits do not drop the converted soup.
#[derive(Debug, Default)]
pub struct TexturedGeometryCache {
    entries: HashMap<Entity, CachedTexturedSoup>,
    seen: HashSet<Entity>,
}

impl TexturedGeometryCache {
    /// Drops geometry whose mesh lanes changed and reports whether those
    /// lanes changed at all.
    ///
    /// The mesh, attributes, attribute-marker and morph-target lanes are
    /// drained here, so the caller must not take them again when building
    /// the record feed. Morph targets are cold-lane data: their change log
    /// replaces a per-frame content hash.
    pub(super) fn begin_frame(&mut self, store: &SmartStore) -> bool {
        self.seen.clear();
        let mesh = drain_lane::<MeshDesc>(store);
        let attributes = drain_lane::<MeshAttributes>(store);
        let use_attributes = drain_lane::<UseMeshAttributes>(store);
        let morphs = drain_cold_lane::<MorphTargets>(store);
        let touched = lane_touched(&mesh)
            || lane_touched(&attributes)
            || lane_touched(&use_attributes)
            || lane_touched(&morphs);
        if mesh.exhaustive
            || attributes.exhaustive
            || use_attributes.exhaustive
            || morphs.exhaustive
        {
            self.entries.clear();
        } else {
            for entity in mesh
                .ids
                .iter()
                .chain(&attributes.ids)
                .chain(&use_attributes.ids)
                .chain(&morphs.ids)
            {
                self.entries.remove(entity);
            }
        }
        touched
    }

    /// Returns the stored soup when this entity is unchanged since the last
    /// frame, and counts the reuse. The returned lanes are shared with the
    /// cache, not copied.
    pub(super) fn reuse(
        &mut self,
        entity: Entity,
        has_images: bool,
        stats: &mut ExtractionStats,
    ) -> Option<SharedSoup> {
        if self
            .entries
            .get(&entity)
            .is_some_and(|cached| cached.had_images != has_images)
        {
            self.entries.remove(&entity);
            return None;
        }
        let cached = self.entries.get(&entity)?;
        if let Some(reason) = cached.fallback {
            note_textured_fallback(stats, reason);
        }
        stats.geometry_cache_hits = stats.geometry_cache_hits.saturating_add(1);
        self.seen.insert(entity);
        Some(SharedSoup {
            vertices: Arc::clone(&cached.vertices),
            indices: Arc::clone(&cached.indices),
            morph_targets: Arc::clone(&cached.morph_targets),
        })
    }

    /// Stores the soup produced for `entity` this frame. The lanes are
    /// shared with the frame output instead of copied.
    pub(super) fn store(&mut self, entity: Entity, soup: &StoredSoup<'_>) {
        self.seen.insert(entity);
        self.entries.insert(
            entity,
            CachedTexturedSoup {
                vertices: Arc::clone(soup.vertices),
                indices: Arc::clone(soup.indices),
                morph_targets: Arc::clone(soup.morph_targets),
                fallback: soup.fallback,
                had_images: soup.had_images,
            },
        );
    }

    /// Drops entries for entities that were not extracted this frame.
    pub(super) fn finish_frame(&mut self) {
        let seen = std::mem::take(&mut self.seen);
        self.entries.retain(|entity, _| seen.contains(entity));
    }
}

fn drain_lane<T: 'static + Send + Sync>(store: &SmartStore) -> ComponentChanges {
    let Some(lane) = store.read_lane::<T>() else {
        return ComponentChanges {
            ids: Vec::new(),
            exhaustive: false,
        };
    };
    lane.enable_change_tracking();
    lane.take_changes()
}

/// Drains the change log of a cold lane. Cold components are stored in a
/// [`ColdComponentStore`](ornis_core::ColdComponentStore), which wraps the
/// same tracked store as a hot lane.
fn drain_cold_lane<T: 'static + Send + Sync>(store: &SmartStore) -> ComponentChanges {
    let Some(lane) = store.read_cold_lane::<T>() else {
        return ComponentChanges {
            ids: Vec::new(),
            exhaustive: false,
        };
    };
    lane.enable_change_tracking();
    lane.take_changes()
}

fn lane_touched(changes: &ComponentChanges) -> bool {
    changes.exhaustive || !changes.ids.is_empty()
}

#[cfg(test)]
mod tests {
    use ornis_assets::scene::MeshDesc;
    use ornis_assets::scene::TransformDesc;
    use ornis_core::Engine;

    use super::super::extract_render_data_cached;
    use super::super::extract_textured_cached;
    use super::super::test_util::push_test_entity;
    use super::super::test_util::test_material;
    use super::super::test_util::test_quad;
    use super::TexturedGeometryCache;

    #[test]
    fn static_custom_mesh_reuses_geometry_until_the_mesh_changes() {
        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        let mut cache = TexturedGeometryCache::default();
        let store = engine.world().store().unwrap();
        let (first, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 0);
        assert_eq!(first.custom_meshes.len(), 1);
        let first_position = first.custom_meshes[0].vertices[0].position;
        let entity = first.custom_meshes[0].entity;

        let (second, changes, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 1);
        assert!(!changes.exhaustive);
        assert_eq!(second.custom_meshes[0].vertices[0].position, first_position);
        assert_eq!(
            second.custom_meshes[0].indices,
            first.custom_meshes[0].indices
        );
        // A hit shares the cache's allocations instead of copying them.
        assert!(std::sync::Arc::ptr_eq(
            &second.custom_meshes[0].vertices,
            &first.custom_meshes[0].vertices
        ));
        assert!(std::sync::Arc::ptr_eq(
            &second.custom_meshes[0].indices,
            &first.custom_meshes[0].indices
        ));

        let store = engine.world_mut().store_mut().unwrap();
        let mut pose = TransformDesc::IDENTITY;
        pose.translation.x = 3.0;
        store.insert(entity, pose);
        let (moved, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 1);
        assert_eq!(moved.custom_meshes[0].vertices[0].position, first_position);
        assert_ne!(
            moved.custom_meshes[0].instance.model_matrix,
            second.custom_meshes[0].instance.model_matrix
        );

        store.insert(
            entity,
            MeshDesc::Custom {
                positions: vec![[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
                indices: vec![0, 1, 2],
            },
        );
        let (edited, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 0);
        assert_ne!(edited.custom_meshes[0].vertices[0].position, first_position);
    }

    /// The plain path (#379) shares the cached lanes like the textured one,
    /// and a mesh edit still misses the cache and escalates the feed as
    /// [`super::super::extract_render_data_with_changes`] does.
    #[test]
    fn plain_extraction_shares_geometry_until_the_mesh_changes() {
        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        let mut cache = TexturedGeometryCache::default();
        let store = engine.world().store().unwrap();
        let (first, changes, _) = extract_render_data_cached(store, &mut cache);
        assert!(changes.exhaustive, "tracking just started");
        let entity = first.custom_meshes[0].entity;
        for _ in 0..2 {
            let (again, changes, stats) = extract_render_data_cached(store, &mut cache);
            assert_eq!(stats.geometry_cache_hits, 1);
            assert!(!changes.exhaustive && changes.ids.is_empty());
            assert!(std::sync::Arc::ptr_eq(
                &again.custom_meshes[0].vertices,
                &first.custom_meshes[0].vertices
            ));
            assert!(std::sync::Arc::ptr_eq(
                &again.custom_meshes[0].indices,
                &first.custom_meshes[0].indices
            ));
        }

        let store = engine.world_mut().store_mut().unwrap();
        store.insert(
            entity,
            MeshDesc::Custom {
                positions: vec![[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
                indices: vec![0, 1, 2],
            },
        );
        let (edited, changes, stats) = extract_render_data_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 0);
        assert!(changes.exhaustive, "a mesh edit rebuilds the records");
        assert!(!std::sync::Arc::ptr_eq(
            &edited.custom_meshes[0].vertices,
            &first.custom_meshes[0].vertices
        ));
        assert_eq!(edited.custom_meshes[0].indices.len(), 3);
    }

    #[test]
    fn adding_material_images_misses_the_geometry_cache() {
        use ornis_assets::material_images::MaterialImages;
        use ornis_texture::CpuImage;
        use ornis_texture::TextureImage;

        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        let mut cache = TexturedGeometryCache::default();
        let store = engine.world().store().unwrap();
        let (first, _, _) = extract_textured_cached(store, &mut cache);
        let entity = first.custom_meshes[0].entity;
        let (_, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 1);

        let store = engine.world_mut().store_mut().unwrap();
        store.insert(
            entity,
            MaterialImages {
                base_color: Some(TextureImage::Rgba8(
                    CpuImage::from_rgba8(1, 1, vec![9, 8, 7, 255]).unwrap(),
                )),
                ..Default::default()
            },
        );
        let (with_maps, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 0);
        assert_eq!(
            with_maps.custom_meshes[0].indices,
            first.custom_meshes[0].indices
        );
    }

    #[test]
    fn an_edit_past_the_first_morph_row_misses_the_cache() {
        use ornis_animation::MorphTarget;
        use ornis_animation::MorphTargets;

        let mut engine = Engine::new();
        push_test_entity(&mut engine, Some(test_quad()), Some(test_material()));
        let mut cache = TexturedGeometryCache::default();
        let store = engine.world().store().unwrap();
        let (first, _, _) = extract_textured_cached(store, &mut cache);
        let entity = first.custom_meshes[0].entity;
        let store = engine.world_mut().store_mut().unwrap();
        store.insert_cold(
            entity,
            MorphTargets::new(vec![MorphTarget::positions(vec![
                [0.0; 3],
                [1.0, 0.0, 0.0],
                [0.0; 3],
                [0.0; 3],
            ])]),
        );
        let (_, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 0);
        let (hit_a, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 1);
        let (hit_b, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 1);
        assert!(
            std::sync::Arc::ptr_eq(
                &hit_a.custom_meshes[0].morph_targets,
                &hit_b.custom_meshes[0].morph_targets
            ),
            "hits share the morph deltas instead of copying them"
        );

        let mut targets = store
            .read_cold_lane::<MorphTargets>()
            .unwrap()
            .get(entity)
            .unwrap()
            .clone();
        targets.targets[0].positions[1][0] = 4.0;
        store.insert_cold(entity, targets);
        let (_, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 0);
    }

    #[test]
    #[ignore = "manual extract cost measurement; run with --ignored --nocapture"]
    fn measure_cached_morph_extraction() {
        use ornis_animation::MorphTarget;
        use ornis_animation::MorphTargets;

        const VERTICES: usize = 21_000;
        const TARGETS: usize = 8;
        const FRAMES: usize = 200;

        let mut engine = Engine::new();
        let positions = vec![[0.0f32, 0.0, 0.0]; VERTICES];
        let indices: Vec<u32> = (0..VERTICES as u32).collect();
        push_test_entity(
            &mut engine,
            Some(MeshDesc::Custom { positions, indices }),
            Some(test_material()),
        );
        let mut cache = TexturedGeometryCache::default();
        let entity = {
            let store = engine.world().store().unwrap();
            extract_textured_cached(store, &mut cache).0.custom_meshes[0].entity
        };
        let targets = (0..TARGETS)
            .map(|_| MorphTarget::positions(vec![[0.1, 0.0, 0.0]; VERTICES]))
            .collect();
        engine
            .world_mut()
            .store_mut()
            .unwrap()
            .insert_cold(entity, MorphTargets::new(targets));
        let store = engine.world().store().unwrap();
        // Warm up: the cold insert misses once.
        let _ = extract_textured_cached(store, &mut cache);
        let start = std::time::Instant::now();
        for _ in 0..FRAMES {
            let (upload, _, stats) = extract_textured_cached(store, &mut cache);
            assert_eq!(stats.geometry_cache_hits, 1);
            assert_eq!(upload.custom_meshes.len(), 1);
        }
        eprintln!(
            "extract cached morph mesh: {:.1} us/frame ({VERTICES} vertices, {TARGETS} targets)",
            start.elapsed().as_secs_f64() * 1e6 / FRAMES as f64
        );
    }
}
