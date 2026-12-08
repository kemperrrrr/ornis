//! Cross-frame cache of converted custom-mesh geometry for textured extraction.
//!
//! A static mesh keeps its vertices, indices and morph targets after the first
//! conversion. The next frame reuses them and still rebuilds the instance
//! matrix and the morph stage from the current pose and weights.

use std::collections::HashMap;
use std::collections::HashSet;
use std::hash::Hash;
use std::hash::Hasher;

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
    /// Converted vertices.
    pub vertices: &'a [Vertex],
    /// Triangle indices.
    pub indices: &'a [u32],
    /// Morph targets aligned with those vertices.
    pub morph_targets: &'a [MorphTarget],
    /// Why the source mesh was drawn, when the textured view was not used.
    pub fallback: Option<TexturedFallbackReason>,
    /// Whether material maps were bound when this soup was converted.
    ///
    /// The split view is selected only while maps are present, so a later
    /// add or remove must miss the cache.
    pub had_images: bool,
}

/// Converted geometry of one static custom mesh.
#[derive(Clone, Debug)]
struct CachedTexturedSoup {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    morph_targets: Vec<MorphTarget>,
    fallback: Option<TexturedFallbackReason>,
    morph_stamp: u64,
    had_images: bool,
}

/// Geometry reused across textured frames, keyed by entity.
///
/// The first frame after change tracking starts rebuilds every entry. Later
/// frames rebuild an entity only when its mesh, imported attributes, morph
/// deltas, or the presence of material maps change. Pose edits do not drop
/// the converted soup.
#[derive(Debug, Default)]
pub struct TexturedGeometryCache {
    entries: HashMap<Entity, CachedTexturedSoup>,
    seen: HashSet<Entity>,
}

impl TexturedGeometryCache {
    /// Drops geometry whose mesh lanes changed and reports whether those
    /// lanes changed at all.
    ///
    /// The three lanes are drained here, so the caller must not take them
    /// again when building the record feed.
    pub(super) fn begin_frame(&mut self, store: &SmartStore) -> bool {
        self.seen.clear();
        let mesh = drain_lane::<MeshDesc>(store);
        let attributes = drain_lane::<MeshAttributes>(store);
        let use_attributes = drain_lane::<UseMeshAttributes>(store);
        let touched =
            lane_touched(&mesh) || lane_touched(&attributes) || lane_touched(&use_attributes);
        if mesh.exhaustive || attributes.exhaustive || use_attributes.exhaustive {
            self.entries.clear();
        } else {
            for entity in mesh
                .ids
                .iter()
                .chain(&attributes.ids)
                .chain(&use_attributes.ids)
            {
                self.entries.remove(entity);
            }
        }
        touched
    }

    /// Returns the stored soup when this entity is unchanged since the last
    /// frame, and counts the reuse.
    pub(super) fn reuse(
        &mut self,
        store: &SmartStore,
        entity: Entity,
        has_images: bool,
        stats: &mut ExtractionStats,
    ) -> Option<(Vec<Vertex>, Vec<u32>, Vec<MorphTarget>)> {
        let stamp = morph_stamp(store, entity);
        if self
            .entries
            .get(&entity)
            .is_some_and(|cached| cached.morph_stamp != stamp || cached.had_images != has_images)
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
        Some((
            cached.vertices.clone(),
            cached.indices.clone(),
            cached.morph_targets.clone(),
        ))
    }

    /// Stores the soup produced for `entity` this frame.
    pub(super) fn store(&mut self, store: &SmartStore, entity: Entity, soup: &StoredSoup<'_>) {
        self.seen.insert(entity);
        self.entries.insert(
            entity,
            CachedTexturedSoup {
                vertices: soup.vertices.to_vec(),
                indices: soup.indices.to_vec(),
                morph_targets: soup.morph_targets.to_vec(),
                fallback: soup.fallback,
                morph_stamp: morph_stamp(store, entity),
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

fn lane_touched(changes: &ComponentChanges) -> bool {
    changes.exhaustive || !changes.ids.is_empty()
}

/// Identity of the cold morph deltas. Weights are staged every frame and
/// are not part of the stamp.
///
/// Every component is hashed. An allocation address is not an identity: the
/// allocator can hand the same pointer to a different buffer after the old
/// one is freed.
fn morph_stamp(store: &SmartStore, entity: Entity) -> u64 {
    let Some(lane) = store.read_cold_lane::<MorphTargets>() else {
        return 0;
    };
    let Some(component) = lane.get(entity) else {
        return 0;
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    component.targets.len().hash(&mut hasher);
    for target in &component.targets {
        hash_lane(&target.positions, &mut hasher);
        hash_lane(target.normals.as_deref().unwrap_or(&[]), &mut hasher);
        hash_lane(target.tangents.as_deref().unwrap_or(&[]), &mut hasher);
    }
    hasher.finish()
}

fn hash_lane(rows: &[[f32; 3]], hasher: &mut impl Hasher) {
    rows.len().hash(hasher);
    for row in rows {
        for component in row {
            component.to_bits().hash(hasher);
        }
    }
}

#[cfg(test)]
mod tests {
    use ornis_assets::scene::MeshDesc;
    use ornis_assets::scene::TransformDesc;
    use ornis_core::Engine;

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
        let (_, _, stats) = extract_textured_cached(store, &mut cache);
        assert_eq!(stats.geometry_cache_hits, 1);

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
}
