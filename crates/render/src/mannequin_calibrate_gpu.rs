//! Per-view discrete LOD sweep against the GPU DAG mannequin (#385).
//!
//! This is a test-only oracle, not a deployed LOD selection policy. It
//! chooses from all 4×3 primitive-level combinations on each evaluated
//! view; fitting on the same view overstates generality. Selection minimizes
//! a fixed difference in source-relative pixel error counts, not visual or
//! subpixel equivalence. Every candidate's actual GPU draw args are checked.

use std::path::PathBuf;

use glam::{Mat4, Vec3};
use ornis_assets::AssetServer;

use super::Renderer3D;
use super::indirect_draw_gpu::offscreen_frame;
use super::mannequin_joint_gpu::{JointMode, capture, joint_frame, joint_geometry};
use super::mannequin_lod_gpu::{dag_triangles, lod_draw, lod_mesh, pixel_metrics, renderers};
use super::mannequin_timer_gpu::Timer;
use crate::lod::LodSelection;
use crate::mesh::Mesh;
use crate::meshlet_cull::DagWalkMode;

/// Score in source-relative error counts: silhouette differences, plus
/// twice the seam-background and four times the interior-hole difference.
/// No RGB score: lighting changes are not silhouette or seam changes.
fn score(dag: [u64; 7], lod: [u64; 7]) -> u64 {
    dag[1].abs_diff(lod[1])
        + dag[2].abs_diff(lod[2])
        + 4 * dag[3].abs_diff(lod[3])
        + 2 * dag[5].abs_diff(lod[5])
}

/// Force a given GPU LOD by placing descending thresholds around the
/// sphere's projected size. This is an oracle, not an automatic policy.
fn force_level(projected_size: f32, level: usize) -> LodSelection {
    assert!(level <= 3, "unsupported LOD level");
    let factors = match level {
        0 => [0.5, 0.25, 0.125],
        1 => [2.0, 0.5, 0.25],
        2 => [4.0, 2.0, 0.5],
        _ => [8.0, 4.0, 2.0],
    };
    LodSelection {
        screen_sizes: factors.map(|f| f * projected_size),
        hysteresis: 0.0,
    }
}

fn set_levels(renderers: &[Renderer3D; 2], projected_size: f32, levels: [usize; 2]) {
    for i in 0..2 {
        renderers[i].set_lod_selection(force_level(projected_size, levels[i]));
    }
}

#[derive(Clone)]
struct Candidate {
    levels: [usize; 2],
    triangles: [u32; 2],
    metrics: [u64; 7],
    score: u64,
    image: Vec<u8>,
}

/// Compare every pair of generated levels, retaining the best score and,
/// only on equal scores, the fewest submitted triangles.
fn sweep(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderers: &[Renderer3D; 2],
    meshes: &[Mesh; 2],
    (vp, projected_size): (Mat4, f32),
    (source, empty, dag): (&[u8], &[u8], [u64; 7]),
    rows: &mut String,
) -> Option<Candidate> {
    let mut best: Option<Candidate> = None;
    for first in 0..meshes[0].lods.len() {
        for second in 0..meshes[1].lods.len() {
            let levels = [first, second];
            set_levels(renderers, projected_size, levels);
            let image = joint_frame((device, queue), renderers, meshes, vp, JointMode::Lod);
            let actual = [
                lod_draw((device, queue), &renderers[0], &meshes[0], vp)?,
                lod_draw((device, queue), &renderers[1], &meshes[1], vp)?,
            ];
            assert_eq!(actual.map(|x| x.0), levels, "forced GPU levels");
            let triangles = actual.map(|x| x.1);
            let metrics = pixel_metrics(source, &image, empty);
            let score = score(dag, metrics);
            rows.push_str(&format!(
                "{first},{second},{},{},{},{},{},{},{score}\n",
                triangles[0], triangles[1], metrics[1], metrics[2], metrics[3], metrics[5]
            ));
            let candidate = Candidate {
                levels,
                triangles,
                metrics,
                score,
                image,
            };
            let key = (score, triangles[0] + triangles[1], first, second);
            let better = best.as_ref().is_none_or(|old| {
                key < (
                    old.score,
                    old.triangles[0] + old.triangles[1],
                    old.levels[0],
                    old.levels[1],
                )
            });
            if better {
                best = Some(candidate);
            }
        }
    }
    best
}

/// Empty fields indicate timestamps unsupported or invalid, not zero time.
fn timing(value: Option<(f64, f64)>) -> (String, String) {
    value.map_or((String::new(), String::new()), |(median, p90)| {
        (format!("{median:.3}"), format!("{p90:.3}"))
    })
}

#[test]
fn gpu_parity_mannequin_per_view_lod_oracle_and_timestamps() {
    let wanted = crate::meshlet_cull::MESHLET_DRAW_FEATURES | wgpu::Features::TIMESTAMP_QUERY;
    let Some((device, queue)) = crate::headless_device("mannequin calibration", wanted, false)
    else {
        return;
    };
    let timer = Timer::new(&device, &queue);
    let adapter = crate::gpu_test::adapter().expect("GPU adapter").get_info();
    let adapter_info = format!(
        "adapter={} backend={:?} type={:?} timestamps={} period_ns={} warmup=5 samples=20",
        adapter.name,
        adapter.backend,
        adapter.device_type,
        timer.is_some(),
        queue.get_timestamp_period()
    );
    eprintln!("mannequin calibration {adapter_info}");
    let mut assets = AssetServer::new();
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let id = assets.load_gltf_file(&path).expect("mannequin");
    let model = assets.model(id).expect("model");
    let (norm, meshes, dags) = joint_geometry(&device, model);
    let lods: [Mesh; 2] =
        std::array::from_fn(|i| lod_mesh(&device, &meshes[i], &model.primitives[i], norm));
    let dag_renderers = renderers(&device, &queue, false);
    let lod_renderers = renderers(&device, &queue, true);
    for (renderer, (mesh, dag)) in dag_renderers.iter().zip(meshes.iter().zip(&dags)) {
        assert!(renderer.set_shared_cluster_dag(&device, mesh, dag));
    }
    let mut summary = String::from(
        "view,distance,foreground,dag_triangles,lod0,lod1,lod_triangles,dag_missing,dag_added,dag_interior,dag_seam_missing,lod_missing,lod_added,lod_interior,lod_seam_missing,score,dag_median_us,dag_p90_us,lod_median_us,lod_p90_us\n",
    );
    let mut all = String::from(
        "view,distance,lod0,lod1,triangles0,triangles1,missing,added,interior,seam_missing,score\n",
    );
    let directions = [
        ("front", Vec3::Z),
        ("oblique", Vec3::new(0.65, 0.1, 0.75).normalize()),
        ("back", -Vec3::Z),
    ];
    for (view, direction) in directions {
        for distance in [4.0_f32, 8.0] {
            let eye = direction * distance;
            let projection = glam::camera::rh::proj::directx::perspective(
                55.0_f32.to_radians(),
                16.0 / 9.0,
                0.1,
                100.0,
            );
            let vp = projection * glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
            let size = projection.y_axis.y / distance;
            for renderer in dag_renderers.iter().chain(&lod_renderers) {
                renderer.set_camera(&queue, &vp.to_cols_array_2d(), eye.to_array());
            }
            let source = joint_frame(
                (&device, &queue),
                &dag_renderers,
                &meshes,
                vp,
                JointMode::Source,
            );
            let mode = JointMode::Dag(DagWalkMode::Walk);
            let dag = joint_frame((&device, &queue), &dag_renderers, &meshes, vp, mode);
            let dag_triangles: u32 = dag_renderers
                .iter()
                .map(|r| dag_triangles(r, &device, &queue).expect("DAG readback"))
                .sum();
            let empty = offscreen_frame(&device, &queue, &dag_renderers[0], |encoder, g| {
                dag_renderers[0].render_gbuffer(&device, encoder, g, &meshes[0], 0);
            });
            let metrics = pixel_metrics(&source, &dag, &empty);
            assert!(metrics[0] > 0 && metrics[0] > metrics[1]);
            let mut rows = String::new();
            let best = sweep(
                (&device, &queue),
                &lod_renderers,
                &lods,
                (vp, size),
                (&source, &empty, metrics),
                &mut rows,
            )
            .expect("GPU LOD sweep");
            for row in rows.lines() {
                all.push_str(&format!("{view},{distance},{row}\n"));
            }
            set_levels(&lod_renderers, size, best.levels);
            // Alternate arm order by distance; the CI machine is noisy and
            // these are diagnostic samples, not controlled production runs.
            let dag_measure = || {
                timer
                    .as_ref()
                    .and_then(|t| t.measure((&device, &queue), &dag_renderers, &meshes, vp, mode))
            };
            let lod_measure = || {
                timer.as_ref().and_then(|t| {
                    t.measure((&device, &queue), &lod_renderers, &lods, vp, JointMode::Lod)
                })
            };
            let (dag_sample, lod_sample) = if distance == 4.0 {
                (dag_measure(), lod_measure())
            } else {
                let lod = lod_measure();
                (dag_measure(), lod)
            };
            let (dag_time, lod_time) = (timing(dag_sample), timing(lod_sample));
            summary.push_str(&format!(
                "{view},{distance},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                metrics[0],
                dag_triangles,
                best.levels[0],
                best.levels[1],
                best.triangles[0] + best.triangles[1],
                metrics[1],
                metrics[2],
                metrics[3],
                metrics[5],
                best.metrics[1],
                best.metrics[2],
                best.metrics[3],
                best.metrics[5],
                best.score,
                dag_time.0,
                dag_time.1,
                lod_time.0,
                lod_time.1
            ));
            if let Some(dir) = std::env::var_os("ORNIS_MANNEQUIN_CAPTURE_DIR") {
                let dir = PathBuf::from(dir);
                capture(&dir, &format!("oracle-{view}-{distance}-lod"), &best.image)
                    .expect("oracle image");
            }
        }
    }
    eprintln!("{summary}");
    if let Some(dir) = std::env::var_os("ORNIS_MANNEQUIN_CAPTURE_DIR") {
        let dir = PathBuf::from(dir);
        std::fs::write(dir.join("lod-oracle-info.txt"), adapter_info).expect("adapter info");
        std::fs::write(dir.join("lod-oracle-summary.csv"), summary).expect("summary CSV");
        std::fs::write(dir.join("lod-oracle-candidates.csv"), all).expect("candidate CSV");
    }
}

#[test]
fn oracle_score_counts_only_the_declared_error_differences() {
    let dag = [100, 10, 2, 1, 20, 3, 55];
    let lod = [100, 12, 1, 0, 20, 5, 99];
    assert_eq!(score(dag, dag), 0);
    assert_eq!(score(dag, lod), 11);
    assert_eq!(score(lod, dag), 11);
}
