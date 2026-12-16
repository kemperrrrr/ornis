//! The cluster DAG of the `dag` scene (#385) and its CPU selection, the
//! fallback the GPU LOD cut of the `_dag` arms replaces.

use std::time::Instant;

use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, DagView};
use ornis_render::camera::Frustum;
use ornis_render::meshlet_cull::{CLUSTER_LOD_THRESHOLD, meshlet_lod_scale};
use ornis_render::{InstanceData, sphere_soup};

use super::report::p50;
use super::scene::{EYE, FRAME_H, RADIUS};

/// Timed runs of the CPU selection; the `select` line reports their p50.
const SELECT_RUNS: usize = 9;

/// The cluster DAG of the unit sphere of `tessellation` (segments, rings):
/// the finest level of the scene's mesh, whose vertices it holds from
/// vertex `0` (`create_sphere_lods`).
pub(super) fn sphere_dag(tessellation: (u32, u32)) -> ClusterDag {
    let (positions, indices) = sphere_soup(1.0, tessellation.0, tessellation.1);
    ClusterDag::build(&positions, &indices)
}

/// The `frame ab <label> cpu_cut select:` line: the CPU selection
/// (`ClusterDag::select`) of `dag` for every instance the camera
/// `view_proj` keeps, with each instance's eye in its object space as the
/// GPU cut takes it — the instances, the clusters and triangles of their
/// cuts, the cut's clusters per DAG level, and the p50 wall time of the
/// selection (the eye transforms included) over [`SELECT_RUNS`] runs on
/// one thread.
pub(super) fn cpu_cut_line(
    label: &str,
    dag: &ClusterDag,
    instances: &[InstanceData],
    view_proj: Mat4,
) -> String {
    let pixels_per_unit =
        meshlet_lod_scale(view_proj, FRAME_H, 1.0).expect("the scene camera is a perspective one");
    let frustum = Frustum::from_view_proj(&view_proj);
    let models: Vec<Mat4> = instances
        .iter()
        .map(|instance| instance.model_matrix)
        .filter(|model| frustum.sphere_visible(model.w_axis.truncate(), RADIUS))
        .collect();
    let eye = Vec3::from_array(EYE);
    let select = || -> Vec<Vec<u32>> {
        models
            .iter()
            .map(|model| {
                dag.select(&DagView {
                    eye: model.inverse().transform_point3(eye).to_array(),
                    pixels_per_unit,
                    threshold: CLUSTER_LOD_THRESHOLD,
                })
            })
            .collect()
    };
    let cuts = select();
    let times = (0..SELECT_RUNS).map(|_| {
        let clock = Instant::now();
        let _ = std::hint::black_box(select());
        clock.elapsed()
    });
    let time = p50(times);
    let set = dag.clusters();
    let clusters: Vec<u32> = cuts.into_iter().flatten().collect();
    let triangles: u64 = clusters
        .iter()
        .map(|&cluster| u64::from(set.meshlets[cluster as usize].triangle_count))
        .sum();
    let levels: Vec<usize> = set
        .levels
        .iter()
        .map(|level| {
            clusters
                .iter()
                .filter(|&&cluster| level.contains(&cluster))
                .count()
        })
        .collect();
    format!(
        "frame ab {label} cpu_cut select: instances {} of {} clusters {} triangles {triangles} \
         levels {levels:?} of dag clusters {} cpu p50 {time:.3} ms",
        models.len(),
        instances.len(),
        clusters.len(),
        set.meshlets.len()
    )
}
