//! Reuses bind-pose rows of a skinned mesh while its bind lanes stay put.
//!
//! GPU skinning uploads the bind pose, not the CPU-skinned result. The bind
//! lanes are `Arc`s, so a later frame with the same allocations reuses the
//! staged vertices, indices and influences.

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use ornis_animation::SkinnedMesh;
use ornis_core::{ComponentStore, Entity};

use super::skinning::SkinInfluences;
use crate::mesh::Vertex;

/// Dense bind-pose cache indexed by mesh entity slot.
#[derive(Default)]
struct BindCache {
    slots: Vec<Option<(Entity, CachedBind)>>,
    live: usize,
}

thread_local! {
    static CACHE: RefCell<BindCache> = RefCell::new(BindCache::default());
    static PRUNE_TICK: Cell<u32> = const { Cell::new(0) };
}

/// Frames between sweeps that drop cache entries of deleted entities.
const PRUNE_EVERY: u32 = 64;

/// Drops cached bind poses whose mesh entity no longer carries a [`SkinnedMesh`].
pub(super) fn retain_live(live: Option<&ComponentStore<SkinnedMesh>>) {
    let live_count = live.map_or(0, |lane| lane.entities.len());
    let sweep = CACHE.with(|cache| cache.borrow().live) > live_count
        || PRUNE_TICK.with(|tick| {
            let next = tick.get().wrapping_add(1);
            tick.set(next);
            next % PRUNE_EVERY == 0
        });
    if !sweep {
        return;
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let mut alive = 0;
        for slot in cache.slots.iter_mut() {
            if let Some((entity, _)) = slot {
                if live.is_some_and(|lane| lane.get(*entity).is_some()) {
                    alive += 1;
                } else {
                    *slot = None;
                }
            }
        }
        cache.live = alive;
    });
}

struct CachedBind {
    positions: usize,
    normals: usize,
    uvs: usize,
    indices_ptr: usize,
    joints: Vec<[u16; 4]>,
    weights: Vec<[f32; 4]>,
    vertices: Arc<[Vertex]>,
    indices: Arc<[u32]>,
    influences: SkinInfluences,
}

/// Staged bind-pose rows, indices and influences.
type BindPose = (Arc<[Vertex]>, Arc<[u32]>, SkinInfluences);

/// Bind-pose payload of `mesh`, rebuilt only when a bind lane changed.
pub(super) fn bind_pose(entity: Entity, mesh: &SkinnedMesh) -> Option<BindPose> {
    let id = entity.entity_id().index();
    if let Some(hit) = CACHE.with(|cache| {
        cache.borrow().slots.get(id).and_then(|slot| {
            slot.as_ref()
                .filter(|(owner, _)| *owner == entity)
                .and_then(|(_, cached)| {
                    cached.matches(mesh).then(|| {
                        (
                            Arc::clone(&cached.vertices),
                            Arc::clone(&cached.indices),
                            cached.influences.clone(),
                        )
                    })
                })
        })
    }) {
        return Some(hit);
    }
    let (vertices, indices, influences) = super::skinning::bind_pose_entry(mesh)?;
    let vertices = Arc::<[Vertex]>::from(vertices);
    let indices = Arc::<[u32]>::from(indices);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.slots.len() <= id {
            cache.slots.resize_with(id + 1, || None);
        }
        if cache.slots[id].is_none() {
            cache.live += 1;
        }
        cache.slots[id] = Some((
            entity,
            CachedBind {
                positions: Arc::as_ptr(&mesh.positions).cast::<()>() as usize,
                normals: Arc::as_ptr(&mesh.normals).cast::<()>() as usize,
                uvs: Arc::as_ptr(&mesh.uvs).cast::<()>() as usize,
                indices_ptr: Arc::as_ptr(&mesh.indices).cast::<()>() as usize,
                joints: mesh.joints.clone(),
                weights: mesh.weights.clone(),
                vertices: Arc::clone(&vertices),
                indices: Arc::clone(&indices),
                influences: influences.clone(),
            },
        ));
    });
    Some((vertices, indices, influences))
}

impl CachedBind {
    fn matches(&self, mesh: &SkinnedMesh) -> bool {
        self.positions == Arc::as_ptr(&mesh.positions).cast::<()>() as usize
            && self.normals == Arc::as_ptr(&mesh.normals).cast::<()>() as usize
            && self.uvs == Arc::as_ptr(&mesh.uvs).cast::<()>() as usize
            && self.indices_ptr == Arc::as_ptr(&mesh.indices).cast::<()>() as usize
            && self.joints == mesh.joints
            && self.weights == mesh.weights
    }
}
