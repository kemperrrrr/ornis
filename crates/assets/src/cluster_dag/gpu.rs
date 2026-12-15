//! The DAG's LOD bounds as the GPU selection reads them
//! (`ornis-gpu-cluster-lod`): one record of [`GPU_LOD_WORDS`] `f32`s per
//! cluster, in cluster order.

use super::{ClusterDag, ClusterLod, LodSphere};

/// `f32` words of one cluster's record: the own sphere's centre and
/// radius, the parent sphere's centre and radius, the own error, the
/// parent's error (negative for a root: the GPU test avoids infinities),
/// two words of padding (three `vec4`s).
pub const GPU_LOD_WORDS: usize = 12;

/// The parent error of a root in a GPU record: any negative value means
/// "always shows".
pub const GPU_ROOT_ERROR: f32 = -1.0;

/// Padding words at the end of a record.
const PADDING: [f32; 2] = [0.0; 2];

impl ClusterLod {
    /// The GPU record of these bounds (see [`GPU_LOD_WORDS`]).
    #[must_use]
    pub fn gpu_record(&self) -> [f32; GPU_LOD_WORDS] {
        let sphere = |sphere: &LodSphere| {
            let [x, y, z] = sphere.center;
            [x, y, z, sphere.radius]
        };
        let parent_error = if self.parent.error.is_finite() {
            self.parent.error
        } else {
            GPU_ROOT_ERROR
        };
        let words = sphere(&self.own)
            .into_iter()
            .chain(sphere(&self.parent))
            .chain([self.own.error, parent_error])
            .chain(PADDING);
        let mut record = [0.0; GPU_LOD_WORDS];
        record
            .iter_mut()
            .zip(words)
            .for_each(|(slot, word)| *slot = word);
        record
    }
}

impl ClusterDag {
    /// The GPU records of every cluster, in cluster order: what the GPU
    /// selection binds as its LOD records.
    // qual:api — the GPU layout of #385; the renderer's DAG upload reads it.
    #[must_use]
    pub fn gpu_lods(&self) -> Vec<f32> {
        self.lods.iter().flat_map(ClusterLod::gpu_record).collect()
    }
}
