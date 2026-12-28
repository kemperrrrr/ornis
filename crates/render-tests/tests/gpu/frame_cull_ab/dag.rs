//! The cluster DAG of the `dag` scene (#385), its CPU selection (the
//! fallback the GPU LOD cut of the `_dag` arms replaces), and the screen
//! error both that cut and the mesh LOD chain draw with.
//!
//! The arms' `gbuffer` columns hold the GPU cut: the meshlet culling, the
//! LOD cut of the DAG with it, is recorded into the g-buffer encoder right
//! before its pass (`render_gbuffer_with_custom`), so both the
//! submit-to-idle wall time and the timestamp bracket of `gbuffer_gpu`
//! contain it.

use std::f32::consts::PI;
use std::time::Instant;

use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, DagView, DagWalk, LodSphere};
use ornis_render::camera::Frustum;
use ornis_render::meshlet_cull::{CLUSTER_LOD_THRESHOLD, meshlet_lod_scale};
use ornis_render::{InstanceData, LodView, Mesh, sphere_lod_chain, sphere_soup};

use super::arms::BENCH_LOD;
use super::report::p50;
use super::scene::{EYE, FRAME_H};

/// Timed runs of the CPU selection (after one warm-up run); the `select`
/// line reports their p50.
const SELECT_RUNS: usize = 9;
/// Largest difference (object units) between the libm sphere the DAG is
/// built from and the scene's mesh: a few `f32` ulps of the unit sphere.
const MIRROR_TOLERANCE: f32 = 1e-6;
/// FNV-1a offset basis and prime of the DAG's checksum.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// The cluster DAG of the unit sphere of `tessellation` (segments, rings):
/// the finest level of the scene's mesh, whose vertices it holds from
/// vertex `0` (`create_sphere_lods`).
///
/// Its positions come from [`sphere_positions`] (`libm`), not from the
/// platform's `sin` / `cos` the mesh uses: those differ by an ulp between
/// macOS and glibc, which builds another DAG (141 clusters on M1, 143 on
/// x86). The `select` line prints the DAG's checksum ([`dag_hash`]), so
/// the runners show that they measure one tree.
pub(super) fn sphere_dag(tessellation: (u32, u32)) -> ClusterDag {
    let (soup, indices) = sphere_soup(1.0, tessellation.0, tessellation.1);
    let positions = sphere_positions(tessellation);
    let close = positions.len() == soup.len()
        && positions.iter().zip(&soup).all(|(ours, mesh)| {
            ours.iter()
                .zip(mesh)
                .all(|(a, b)| (a - b).abs() <= MIRROR_TOLERANCE)
        });
    assert!(close, "the libm sphere {tessellation:?} is the mesh's");
    ClusterDag::build(&positions, &indices)
}

/// The vertex positions of the unit `sphere_soup` of `(sectors, stacks)`
/// (at least 3 × 2, which `sphere_soup` would raise), each computed with
/// `libm`'s `sinf` / `cosf`: the same bits on every platform.
fn sphere_positions((sectors, stacks): (u32, u32)) -> Vec<[f32; 3]> {
    let sector_step = 2.0 * PI / sectors as f32;
    let stack_step = PI / stacks as f32;
    (0..=stacks)
        .flat_map(|stack| {
            let stack_angle = PI / 2.0 - stack as f32 * stack_step;
            let (xy, z) = (libm::cosf(stack_angle), libm::sinf(stack_angle));
            (0..=sectors).map(move |sector| {
                let sector_angle = sector as f32 * sector_step;
                [
                    xy * libm::cosf(sector_angle),
                    xy * libm::sinf(sector_angle),
                    z,
                ]
            })
        })
        .collect()
}

/// FNV-1a over the DAG's clusters (ranges, vertices, triangles, levels)
/// and the bits of every cluster's own and parent error: equal on two
/// runners only for one tree.
fn dag_hash(dag: &ClusterDag) -> u64 {
    let set = dag.clusters();
    let ranges = set.meshlets.iter().flat_map(|meshlet| {
        [
            meshlet.vertex_offset,
            meshlet.vertex_count,
            meshlet.triangle_offset,
            meshlet.triangle_count,
        ]
    });
    let triangles = set
        .triangles
        .iter()
        .map(|&[a, b, c]| u32::from_le_bytes([a, b, c, 0]));
    let levels = set.levels.iter().flat_map(|level| [level.start, level.end]);
    let errors = dag
        .lods()
        .iter()
        .flat_map(|lod| [lod.own.error.to_bits(), lod.parent.error.to_bits()]);
    ranges
        .chain(set.vertices.iter().copied())
        .chain(triangles)
        .chain(levels)
        .chain(errors)
        .fold(FNV_OFFSET, |hash, word| {
            (hash ^ u64::from(word)).wrapping_mul(FNV_PRIME)
        })
}

/// The `dag` scene under its camera: the instances the camera keeps and
/// the view their cuts are chosen for.
pub(super) struct DagCamera {
    /// The instances' model matrices.
    models: Vec<Mat4>,
    /// Instances of the scene, kept or not.
    total: usize,
    /// Pixels one unit covers at distance one.
    pixels_per_unit: f32,
    /// The camera's view-projection (for the LOD chain's levels).
    view_proj: Mat4,
}

/// The radius of the unit sphere `model` places (the scenes scale their
/// spheres uniformly).
fn radius(model: &Mat4) -> f32 {
    model.x_axis.truncate().length()
}

impl DagCamera {
    /// The instances of `instances` that `view_proj` keeps.
    pub(super) fn new(instances: &[InstanceData], view_proj: Mat4) -> Self {
        let pixels_per_unit = meshlet_lod_scale(view_proj, FRAME_H, 1.0)
            .expect("the scene camera is a perspective one");
        let frustum = Frustum::from_view_proj(&view_proj);
        let models = instances
            .iter()
            .map(|instance| instance.model_matrix)
            .filter(|model| frustum.sphere_visible(model.w_axis.truncate(), radius(model)))
            .collect();
        Self {
            models,
            total: instances.len(),
            pixels_per_unit,
            view_proj,
        }
    }

    /// Every kept instance's eye in its object space, as the GPU cut takes
    /// it.
    fn eyes(&self) -> Vec<[f32; 3]> {
        let eye = Vec3::from_array(EYE);
        let eyes = self.models.iter();
        eyes.map(|model| model.inverse().transform_point3(eye).to_array())
            .collect()
    }

    /// The CPU view of an instance whose object-space eye is `eye`.
    fn view(&self, eye: [f32; 3]) -> DagView {
        DagView {
            eye,
            pixels_per_unit: self.pixels_per_unit,
            threshold: CLUSTER_LOD_THRESHOLD,
        }
    }
}

/// The `frame ab <label> cpu_cut select:` line: the DAG's size and
/// checksum, then the CPU selection (`ClusterDag::select`) of `dag` for
/// every instance `camera` keeps — the clusters and triangles of their
/// cuts and the cuts' clusters per DAG level — and the p50 wall times, on
/// one thread, of the object-space eyes (`eyes`), of the selection from
/// those eyes (`select`, every cluster tested) and of the walk of the
/// DAG's hierarchy (`walk`, `ClusterDag::walk`) over [`SELECT_RUNS`] runs
/// after a warm-up, with the nodes and clusters the walks tested against
/// the flat selection's instances × clusters. The walks must find the
/// flat cuts. Both write into reused lists; each cut is still the `Vec`
/// `select` or `walk` returns.
pub(super) fn cpu_cut_line(label: &str, dag: &ClusterDag, camera: &DagCamera) -> String {
    let mut eyes = Vec::new();
    let eye_time = timed(&mut || eyes = std::hint::black_box(camera.eyes()));
    let mut cuts: Vec<Vec<u32>> = Vec::with_capacity(eyes.len());
    let select_time = timed(&mut || {
        cuts.clear();
        cuts.extend(eyes.iter().map(|&eye| dag.select(&camera.view(eye))));
        let _ = std::hint::black_box(&cuts);
    });
    let mut walks: Vec<DagWalk> = Vec::with_capacity(eyes.len());
    let walk_time = timed(&mut || {
        walks.clear();
        walks.extend(eyes.iter().map(|&eye| dag.walk(&camera.view(eye))));
        let _ = std::hint::black_box(&walks);
    });
    let same = walks
        .iter()
        .zip(&cuts)
        .all(|(walk, cut)| walk.clusters == *cut);
    assert!(same, "{label}: the walks find the flat cuts");
    let walked_nodes: usize = walks.iter().map(|walk| walk.nodes).sum();
    let walked_clusters: usize = walks.iter().map(|walk| walk.tested).sum();
    let set = dag.clusters();
    let flat = eyes.len() * set.meshlets.len();
    let clusters: Vec<u32> = cuts.into_iter().flatten().collect();
    let levels: Vec<usize> = set
        .levels
        .iter()
        .map(|level| {
            let inside = clusters.iter().filter(|&cluster| level.contains(cluster));
            inside.count()
        })
        .collect();
    format!(
        "frame ab {label} cpu_cut select: dag clusters {} levels {} hash {:016x}; \
         instances {} of {} clusters {} triangles {} levels {levels:?}; \
         cpu p50 eyes {eye_time:.3} ms select {select_time:.3} ms walk {walk_time:.3} ms; \
         walk tested nodes {walked_nodes} clusters {walked_clusters} of {flat}",
        set.meshlets.len(),
        set.levels.len(),
        dag_hash(dag),
        camera.models.len(),
        camera.total,
        clusters.len(),
        cut_triangles(dag, &clusters),
    )
}

/// p50 wall time (ms) of `run` over [`SELECT_RUNS`] runs after one
/// warm-up run.
fn timed(run: &mut dyn FnMut()) -> f64 {
    run();
    let times = (0..SELECT_RUNS).map(|_| {
        let clock = Instant::now();
        run();
        clock.elapsed()
    });
    p50(times)
}

/// Triangles of the DAG's `clusters`.
fn cut_triangles(dag: &ClusterDag, clusters: &[u32]) -> u64 {
    let meshlets = &dag.clusters().meshlets;
    clusters
        .iter()
        .map(|&cluster| u64::from(meshlets[cluster as usize].triangle_count))
        .sum()
}

/// The screen error (pixels) of a whole unit sphere drawn with `error`
/// object units of error under `view`, measured as the DAG measures its
/// clusters (at the sphere's point nearest the eye).
fn sphere_error(view: &DagView, error: f32) -> f32 {
    let sphere = LodSphere {
        center: Vec3::ZERO.to_array(),
        radius: 1.0,
        error,
    };
    view.projected_error(&sphere)
}

/// The largest distance (object units) between the unit sphere and its
/// `(sectors, stacks)` UV tessellation: at the centre of an equator quad,
/// half a sector and half a stack from its corners.
fn facet_depth((sectors, stacks): (u32, u32)) -> f32 {
    let half_sector = PI / sectors as f32;
    let half_stack = PI / (2.0 * stacks as f32);
    1.0 - half_sector.cos() * half_stack.cos()
}

/// p50 and largest of `values` (NaN and zero when empty).
fn p50_max(mut values: Vec<f32>) -> (f32, f32) {
    values.sort_by(f32::total_cmp);
    let middle = values.get(values.len().saturating_sub(1) / 2);
    let max = values.last().copied().unwrap_or(0.0);
    (middle.copied().unwrap_or(f32::NAN), max)
}

/// The `frame ab <label> lod_vs_dag quality:` line: for every instance
/// `camera` keeps, the triangles and the screen error of the level of the
/// mesh LOD chain (`mesh`, of the sphere `tessellation`) it takes under
/// [`BENCH_LOD`] (from level 0, so the hysteresis does not apply), against
/// the triangles of its DAG cut and the largest own error of that cut's
/// clusters — both per-instance errors as the p50 and the largest over the
/// instances, in pixels, both before any frustum, cone, or pixel test.
///
/// A level's error is an estimate: its facet depth ([`facet_depth`]) less
/// level 0's, the deviation from the mesh the DAG is built from, measured
/// as the DAG measures its clusters ([`sphere_error`]). It tells whether
/// the two draw at a like error, which [`BENCH_LOD`] does not aim for.
pub(super) fn quality_line(
    label: &str,
    dag: &ClusterDag,
    (mesh, tessellation): (&Mesh, (u32, u32)),
    camera: &DagCamera,
) -> String {
    let lod = LodView::of(BENCH_LOD, &camera.view_proj).expect("the bench LOD has boundaries");
    let chain = sphere_lod_chain(tessellation);
    let finest = facet_depth(chain[0]);
    let mut levels = vec![0usize; chain.len()];
    let (mut chain_triangles, mut dag_triangles) = (0u64, 0u64);
    let (mut chain_errors, mut dag_errors) = (Vec::new(), Vec::new());
    for (model, eye) in camera.models.iter().zip(camera.eyes()) {
        let view = camera.view(eye);
        let level = usize::from(lod.level(model.w_axis.truncate(), radius(model), 0));
        let level = level.min(chain.len() - 1);
        levels[level] += 1;
        chain_triangles += u64::from(mesh.lod(level).triangles());
        chain_errors.push(sphere_error(&view, facet_depth(chain[level]) - finest));
        let cut = dag.select(&view);
        dag_triangles += cut_triangles(dag, &cut);
        let own = cut
            .iter()
            .map(|&cluster| view.projected_error(&dag.lods()[cluster as usize].own));
        dag_errors.push(own.fold(0.0, f32::max));
    }
    let (chain_p50, chain_max) = p50_max(chain_errors);
    let (dag_p50, dag_max) = p50_max(dag_errors);
    format!(
        "frame ab {label} lod_vs_dag quality: lod chain triangles {chain_triangles} \
         levels {levels:?} error p50 {chain_p50:.3} max {chain_max:.3} px; \
         dag cut triangles {dag_triangles} error p50 {dag_p50:.3} max {dag_max:.3} px"
    )
}
