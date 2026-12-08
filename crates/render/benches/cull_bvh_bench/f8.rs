//! #337 F8 scenes and cells shared by the wall-clock series in
//! `tests/cull_bvh_scenes.rs` and the Callgrind bench `cull_bvh_iai`: a
//! clustered cloud, a cloud whose radii spread over two orders of
//! magnitude, and one [`Cell`] per scene and visible share.
//!
//! Every path of a cell reads the same prepared sphere mirror, as the
//! renderer does (#337 review F-05): [`Cell::linear`] is the renderer's
//! `Linear` / `Auto` scan ([`SphereLanes`]), [`Cell::scalar`] the
//! per-sphere scan of an array-of-structs mirror, [`Cell::bvh_query`] the
//! tree. The frame cells add the update of the staged 1 % jitter to the
//! measured work: [`Cell::linear_frame`] writes the moved lanes,
//! [`Cell::bvh_frame`] runs the dirty sync. The matrix-based
//! [`compact_visible_indices`] (which derives every sphere from two
//! matrices per call) is only the parity reference, never a baseline.

use glam::{Mat4, Quat, Vec3};
use ornis_render::camera::Frustum;
use ornis_render::{
    CullBvh, CullScratch, InstanceData, MaterialIdx, SphereLanes, compact_visible_indices,
};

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

/// One scene at one visible share, with the mirrors and the tree built and
/// one frame of 1 % jitter staged.
pub(crate) struct Cell {
    /// Scene instances (the matrix-based parity reference only).
    instances: Vec<InstanceData>,
    /// Camera hitting the visible share.
    frustum: Frustum,
    /// Camera matrix of [`Self::frustum`].
    view_proj: Mat4,
    /// Array-of-structs sphere mirror of the scene.
    spheres: Vec<(Vec3, f32)>,
    /// Structure-of-arrays mirror of the scene (the renderer's).
    lanes: SphereLanes,
    /// Tree over the scene spheres.
    bvh: CullBvh,
    /// Query scratch.
    scratch: CullScratch,
    /// Output list of every path.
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
        let view_proj = camera_for_share(&instances, percent);
        Self {
            frustum: Frustum::from_view_proj(&view_proj),
            view_proj,
            lanes: SphereLanes::from_spheres(&spheres),
            bvh: CullBvh::from_spheres(&spheres),
            scratch: CullScratch::new(),
            visible: Vec::new(),
            instances,
            spheres,
            moved,
            dirty,
        }
    }

    /// Visible count of the renderer's linear scan over the unmoved scene.
    pub(crate) fn linear(&mut self) -> usize {
        let limit = self.lanes.len();
        self.lanes.scan(&self.frustum, limit, &mut self.visible);
        self.visible.len()
    }

    /// Visible count of the per-sphere scan of the array-of-structs mirror.
    pub(crate) fn scalar(&self) -> usize {
        let visible = |sphere: &&(Vec3, f32)| self.frustum.sphere_visible(sphere.0, sphere.1);
        self.spheres.iter().filter(visible).count()
    }

    /// Visible count of one BVH query over the unmoved scene.
    pub(crate) fn bvh_query(&mut self) -> usize {
        self.bvh
            .query_frustum_into(&self.frustum, &mut self.scratch, &mut self.visible);
        self.visible.len()
    }

    /// Visible count of one linear frame: the moved lanes written and
    /// their groups refitted, then the scan.
    pub(crate) fn linear_frame(&mut self) -> usize {
        for &slot in &self.dirty {
            self.lanes.set(slot as usize, self.moved[slot as usize]);
        }
        self.lanes.tighten();
        self.linear()
    }

    /// Visible count of one BVH frame: dirty sync of the staged jitter,
    /// then the query.
    pub(crate) fn bvh_frame(&mut self) -> usize {
        self.bvh.sync_spheres_changed(&self.moved, &self.dirty);
        self.bvh_query()
    }

    /// Visible count of the matrix-based linear pass over the unmoved
    /// scene: the parity reference of [`Self::linear`].
    pub(crate) fn reference(&self) -> usize {
        compact_visible_indices(&self.instances, &self.view_proj).len()
    }

    /// Visible count of the per-sphere scan over the jittered spheres: the
    /// parity reference of the frame cells.
    pub(crate) fn reference_moved(&self) -> usize {
        let visible = |sphere: &&(Vec3, f32)| self.frustum.sphere_visible(sphere.0, sphere.1);
        self.moved.iter().filter(visible).count()
    }
}
