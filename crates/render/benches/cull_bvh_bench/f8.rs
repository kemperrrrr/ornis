//! #337 F8 scenes and cells shared by the wall-clock series in
//! `tests/cull_bvh_scenes.rs` and the Callgrind bench `cull_bvh_iai`: a
//! clustered cloud, a cloud whose radii spread over two orders of
//! magnitude, and one [`Cell`] per scene and visible share that runs the
//! linear pass, the BVH query, and one BVH frame (dirty sync plus query).

use glam::{Mat4, Quat, Vec3};
use ornis_render::camera::Frustum;
use ornis_render::{CullBvh, CullScratch, InstanceData, MaterialIdx, compact_visible_indices};

use crate::scene::{MOVER_STRIDE, Rng, SEED, camera_for_share, cloud, spheres_of};

/// Cluster centres of the clustered scene.
const CLUSTERS: usize = 24;
/// Half extent (m) of one cluster.
const CLUSTER_HALF: f32 = 12.0;
/// Radius range (m) of the spread scene: two orders of magnitude.
const SPREAD_RADII: (f32, f32) = (0.05, 5.0);
/// Radius range (m) of the clustered scene.
const CLUSTER_RADII: (f32, f32) = (0.3, 2.8);
/// Half extent (m) of the per-frame jitter.
pub(crate) const JITTER: f32 = 0.5;
/// Half extent (m) of the cloud the shared scene module fills.
pub(crate) const CLOUD_HALF: f32 = 200.0;

/// Uniform value in `[0, 1)` from the shared generator.
fn unit(rng: &mut Rng) -> f32 {
    (rng.point().x / CLOUD_HALF + 1.0) / 2.0
}

/// Instance whose bounding sphere is `(center, radius)`.
pub(crate) fn instance_at(center: Vec3, radius: f32) -> InstanceData {
    InstanceData {
        model_matrix: Mat4::from_scale_rotation_translation(
            Vec3::splat(radius),
            Quat::IDENTITY,
            center,
        ),
        normal_matrix: Mat4::IDENTITY,
        material_index: MaterialIdx::from_raw(0),
    }
}

/// `count` instances in [`CLUSTERS`] dense clusters.
fn clustered(count: usize, rng: &mut Rng) -> Vec<InstanceData> {
    let centres: Vec<Vec3> = (0..CLUSTERS).map(|_| rng.point()).collect();
    (0..count)
        .map(|index| {
            let offset = rng.point() / CLOUD_HALF * CLUSTER_HALF;
            let (low, high) = CLUSTER_RADII;
            let radius = low + (high - low) * unit(rng);
            instance_at(centres[index % CLUSTERS] + offset, radius)
        })
        .collect()
}

/// `count` uniformly placed instances with log-uniform radii over
/// [`SPREAD_RADII`].
fn spread(count: usize, rng: &mut Rng) -> Vec<InstanceData> {
    let (low, high) = SPREAD_RADII;
    (0..count)
        .map(|_| instance_at(rng.point(), low * (high / low).powf(unit(rng))))
        .collect()
}

/// The three F8 scenes, labelled.
pub(crate) fn scenes(count: usize) -> [(&'static str, Vec<InstanceData>); 3] {
    let mut rng = Rng(SEED);
    [
        ("uniform", cloud(count, &mut rng)),
        ("clustered", clustered(count, &mut rng)),
        ("spread", spread(count, &mut rng)),
    ]
}

/// One scene at one visible share, with the tree built and one frame of
/// 1 % jitter staged.
pub(crate) struct Cell {
    /// Scene instances (the linear pass input).
    instances: Vec<InstanceData>,
    /// Camera hitting the visible share.
    view_proj: Mat4,
    /// Tree over the scene spheres.
    bvh: CullBvh,
    /// Query scratch.
    scratch: CullScratch,
    /// Query output.
    visible: Vec<u32>,
    /// Scene spheres after the staged jitter.
    moved: Vec<(Vec3, f32)>,
    /// Slots the staged jitter moved.
    dirty: Vec<u32>,
}

impl Cell {
    /// Cell over the `count`-instance scene `name` at `percent` % visible.
    ///
    /// # Panics
    ///
    /// When `name` is not one of [`scenes`].
    pub(crate) fn new(name: &str, count: usize, percent: usize) -> Self {
        let scenes = scenes(count);
        let (_, instances) = scenes
            .into_iter()
            .find(|(label, _)| *label == name)
            .expect("known F8 scene");
        let spheres = spheres_of(&instances);
        let dirty: Vec<u32> = (0..count as u32).step_by(MOVER_STRIDE).collect();
        let mut moved = spheres.clone();
        let mut rng = Rng(SEED ^ count as u64);
        for &slot in &dirty {
            moved[slot as usize].0 += rng.point() / CLOUD_HALF * JITTER;
        }
        Self {
            view_proj: camera_for_share(&instances, percent),
            bvh: CullBvh::from_spheres(&spheres),
            scratch: CullScratch::new(),
            visible: Vec::new(),
            instances,
            moved,
            dirty,
        }
    }

    /// Visible count of the reference linear pass.
    pub(crate) fn linear(&self) -> usize {
        compact_visible_indices(&self.instances, &self.view_proj).len()
    }

    /// Visible count of one BVH query over the unmoved scene.
    pub(crate) fn bvh_query(&mut self) -> usize {
        let frustum = Frustum::from_view_proj(&self.view_proj);
        self.bvh
            .query_frustum_into(&frustum, &mut self.scratch, &mut self.visible);
        self.visible.len()
    }

    /// Visible count of one BVH frame: dirty sync of the staged jitter,
    /// then the query.
    pub(crate) fn bvh_frame(&mut self) -> usize {
        self.bvh.sync_spheres_changed(&self.moved, &self.dirty);
        self.bvh_query()
    }

    /// Visible count of the linear pass over the jittered spheres, the
    /// reference of [`Self::bvh_frame`].
    pub(crate) fn linear_moved(&self) -> usize {
        let frustum = Frustum::from_view_proj(&self.view_proj);
        let visible = |sphere: &&(Vec3, f32)| frustum.sphere_visible(sphere.0, sphere.1);
        self.moved.iter().filter(visible).count()
    }
}
