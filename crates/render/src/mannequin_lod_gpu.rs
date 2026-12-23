//! Static source/DAG/ordinary-LOD image and GPU draw-count probe (#385).
//!
//! This reuses the joint test frame; it is not a performance benchmark or
//! a production multi-batch path. The LOD screen-size policy is illustrative,
//! not calibrated to the DAG's one-pixel error threshold.

use std::path::PathBuf;

use glam::{Mat4, Vec3};
use ornis_assets::{AssetServer, ModelPrimitive, mesh_lod::generate_lod_chain};
use wgpu::util::DeviceExt;

use super::indirect_draw_gpu::offscreen_frame;
use super::mannequin_joint_gpu::{
    JointMode, capture, class, joint_camera, joint_frame, joint_geometry, materials,
};
use super::meshlet_draw_gpu::lit_renderer;
use super::{Renderer3D, read_lock, test_util};
use crate::gpu_culling::lod::{LEVEL_ARGS_BYTES, level_args_bytes};
use crate::lod::{LodSelection, LodView};
use crate::mesh::{LodLevel, Mesh};
use crate::meshlet_cull::DagWalkMode;

const WIDTH: usize = 320;
const HEIGHT: usize = 180;
/// A probe policy, deliberately not presented as equal-error calibration.
const LOD: LodSelection = LodSelection {
    screen_sizes: [0.9, 0.45, 0.2],
    hysteresis: 0.0,
};

/// Upload generated levels over the exact vertex buffer the DAG uses.
pub(super) fn lod_mesh(
    device: &wgpu::Device,
    source: &Mesh,
    primitive: &ModelPrimitive,
    (center, radius): (Vec3, f32),
) -> Mesh {
    let positions: Vec<_> = primitive
        .mesh
        .positions
        .iter()
        .map(|p| ((Vec3::from(*p) - center) / radius).to_array())
        .collect();
    let chain = generate_lod_chain(&positions, &primitive.mesh.indices);
    let levels = chain
        .levels
        .iter()
        .map(|range| LodLevel {
            first_index: range.start,
            index_count: range.end - range.start,
            base_vertex: 0,
        })
        .collect();
    Mesh {
        vertex_buffer: source.vertex_buffer.clone(),
        index_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mannequin LOD indices"),
            contents: bytemuck::cast_slice(&chain.indices),
            usage: wgpu::BufferUsages::INDEX,
        }),
        num_indices: source.num_indices,
        vertex_count: source.vertex_count,
        bounding_radius: source.bounding_radius,
        lods: levels,
    }
}

/// GPU-written LOD instance counts and triangle total, not a CPU estimate.
pub(super) fn lod_draw(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderer: &Renderer3D,
    mesh: &Mesh,
    vp: Mat4,
) -> Option<(usize, u32)> {
    let guard = read_lock(&renderer.culler);
    let culler = guard.as_ref()?;
    let levels = culler.drawn_levels();
    assert_eq!(levels as usize, mesh.lods.len());
    let bytes =
        crate::read_bytes_back(device, queue, &culler.args_buffer, level_args_bytes(levels))?;
    let words: Vec<u32> = bytemuck::pod_collect_to_vec(&bytes);
    let stride = LEVEL_ARGS_BYTES as usize / std::mem::size_of::<u32>();
    let active: Vec<_> = (0..levels as usize)
        .filter(|&i| words[i * stride + 1] != 0)
        .collect();
    assert_eq!(active.len(), 1, "one visible instance in one LOD level");
    let level = active[0];
    assert_eq!(words[level * stride + 1], 1);
    assert_eq!(words[level * stride], mesh.lods[level].index_count);
    assert_eq!(words[level * stride + 2], mesh.lods[level].first_index);
    let expected = LodView::of(renderer.lod_selection(), &vp)?.level(Vec3::ZERO, 1.0, 0);
    assert_eq!(
        level,
        usize::from(expected).min(mesh.lods.len() - 1),
        "GPU LOD selection"
    );
    Some((level, words[level * stride] / 3))
}

/// Sum the actual meshlet indirect draw records after GPU frustum/cone culling.
pub(super) fn dag_triangles(
    renderer: &Renderer3D,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> Option<u32> {
    let snapshot = renderer.read_meshlet_snapshot(device, queue)?;
    let indices: u32 = snapshot.draws.iter().map(|draw| draw[0] * draw[1]).sum();
    assert!(indices > 0 && indices.is_multiple_of(3));
    Some(indices / 3)
}

/// Source-relative screen-space diagnostics; no equal-quality claim.
pub(super) fn pixel_metrics(source: &[u8], candidate: &[u8], empty: &[u8]) -> [u64; 7] {
    let reference: Vec<_> = source
        .chunks_exact(4)
        .zip(empty.chunks_exact(4))
        .map(|(pixel, background)| class(pixel, background))
        .collect();
    let result: Vec<_> = candidate
        .chunks_exact(4)
        .zip(empty.chunks_exact(4))
        .map(|(pixel, background)| class(pixel, background))
        .collect();
    let mut metrics = [0; 7];
    for y in 1..HEIGHT - 1 {
        for x in 1..WIDTH - 1 {
            let i = y * WIDTH + x;
            let s = reference[i];
            let d = result[i];
            let neighbors = [i - 1, i + 1, i - WIDTH, i + WIDTH];
            metrics[0] += u64::from(s != 0);
            metrics[1] += u64::from(s != 0 && d == 0);
            metrics[2] += u64::from(s == 0 && d != 0);
            metrics[3] +=
                u64::from(s != 0 && d == 0 && neighbors.iter().all(|&n| reference[n] != 0));
            let seam = (s == 1 || s == 2) && neighbors.iter().any(|&n| reference[n] == 3 - s);
            metrics[4] += u64::from(seam);
            metrics[5] += u64::from(seam && d == 0);
            metrics[6] += u64::from(source[i * 4..i * 4 + 3] != candidate[i * 4..i * 4 + 3]);
        }
    }
    metrics
}

/// One measured row: triangle counts, selected LOD levels and the pixel
/// metrics of the candidate against the reference.
struct RowStats {
    triangles: [u32; 2],
    levels: [i32; 2],
    metrics: [u64; 7],
}

/// Emit one CSV row; image-space columns use reference foreground/colour.
fn row(view: &str, distance: f32, mode: &str, stats: RowStats) -> String {
    let RowStats {
        triangles,
        levels,
        metrics,
    } = stats;
    format!(
        "{view},{distance},{mode},{},{},{},{},{},{},{},{},{},{},{}\n",
        triangles[0],
        triangles[1],
        levels[0],
        levels[1],
        metrics[0],
        metrics[1],
        metrics[2],
        metrics[3],
        metrics[4],
        metrics[5],
        metrics[6]
    )
}

/// Upload the same two diagnostic materials to each renderer.
pub(super) fn renderers(device: &wgpu::Device, queue: &wgpu::Queue, lod: bool) -> [Renderer3D; 2] {
    std::array::from_fn(|_| {
        let renderer = lit_renderer(device, queue);
        renderer.upload_materials(device, queue, &materials());
        renderer.set_indirect_draw(true);
        renderer.set_meshlet_culling(!lod);
        renderer.set_meshlet_pixel_culling(false);
        if lod {
            renderer.set_lod_selection(LOD);
        }
        renderer
    })
}

/// Geometry and renderer state shared by the two static mannequin probes.
pub(super) struct LodFixture {
    pub(super) meshes: [Mesh; 2],
    pub(super) lods: [Mesh; 2],
    pub(super) dag_renderers: [Renderer3D; 2],
    pub(super) lod_renderers: [Renderer3D; 2],
}

/// The same two meshes, LOD chains and independent renderers for both probes.
pub(super) fn lod_fixture(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<LodFixture> {
    let mut assets = AssetServer::new();
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let id = assets.load_gltf_file(&path).ok()?;
    let model = assets.model(id)?;
    let (norm, meshes, dags) = joint_geometry(device, model);
    let lods: [Mesh; 2] =
        std::array::from_fn(|i| lod_mesh(device, &meshes[i], &model.primitives[i], norm));
    assert!(lods.iter().all(|mesh| mesh.lods.len() > 1));
    let dag_renderers = renderers(device, queue, false);
    let lod_renderers = renderers(device, queue, true);
    for (renderer, (mesh, dag)) in dag_renderers.iter().zip(meshes.iter().zip(&dags)) {
        assert!(renderer.set_shared_cluster_dag(device, mesh, dag));
    }
    Some(LodFixture {
        meshes,
        lods,
        dag_renderers,
        lod_renderers,
    })
}

#[test]
fn gpu_parity_mannequin_source_dag_and_lod_views() {
    let Some((device, queue)) = test_util::try_device() else {
        return;
    };
    let LodFixture {
        meshes,
        lods,
        dag_renderers,
        lod_renderers,
    } = lod_fixture(&device, &queue).expect("mannequin fixture");
    let mut csv = String::from(
        "view,distance,mode,triangles_part0,triangles_part1,lod_part0,lod_part1,source_pixels,missing_pixels,added_pixels,interior_missing,source_seam_pixels,seam_background_pixels,changed_rgb_pixels\n",
    );
    let mut saw_coarse = false;
    let directions = [
        ("front", Vec3::Z),
        ("oblique", Vec3::new(0.65, 0.1, 0.75).normalize()),
        ("back", -Vec3::Z),
    ];
    let mut cameras: Vec<_> = directions
        .into_iter()
        .flat_map(|(view, direction)| {
            [2.0_f32, 4.0, 8.0].map(move |distance| (view, direction, distance, 55.0_f32))
        })
        .collect();
    // The same viewport with a narrower FOV: genuine extra raster detail,
    // not a nearest-neighbour enlargement of the original PNG.
    cameras.push(("front-detail", Vec3::Z, 2.0, 25.0));
    for (view, direction, distance, fov) in cameras {
        let (eye, vp, _) = joint_camera(direction, distance, fov);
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
        let dag = joint_frame(
            (&device, &queue),
            &dag_renderers,
            &meshes,
            vp,
            JointMode::Dag(DagWalkMode::Walk),
        );
        let dag_tris = std::array::from_fn(|i| {
            dag_triangles(&dag_renderers[i], &device, &queue).expect("DAG draw readback")
        });
        let lod = joint_frame((&device, &queue), &lod_renderers, &lods, vp, JointMode::Lod);
        let selected: [(usize, u32); 2] = std::array::from_fn(|i| {
            lod_draw((&device, &queue), &lod_renderers[i], &lods[i], vp).expect("LOD draw readback")
        });
        saw_coarse |= selected.iter().any(|(level, _)| *level > 0);
        if selected.iter().all(|(level, _)| *level == 0) {
            assert!(
                source == lod,
                "{view} {distance}: finest LOD differs from source"
            );
        }
        let empty = offscreen_frame(&device, &queue, &dag_renderers[0], |encoder, g| {
            dag_renderers[0].render_gbuffer(&device, encoder, g, &meshes[0], 0);
        });
        for (mode, image, tris, levels) in [
            ("dag", &dag, dag_tris, [-1, -1]),
            (
                "lod",
                &lod,
                selected.map(|(_, tris)| tris),
                selected.map(|(level, _)| level as i32),
            ),
        ] {
            let metrics = pixel_metrics(&source, image, &empty);
            assert!(
                metrics[0] > 0 && metrics[0] > metrics[1],
                "{view} {distance} {mode}: source or candidate empty"
            );
            csv.push_str(&row(
                view,
                distance,
                mode,
                RowStats {
                    triangles: tris,
                    levels,
                    metrics,
                },
            ));
        }
        if let Some(dir) = std::env::var_os("ORNIS_MANNEQUIN_CAPTURE_DIR") {
            let dir = PathBuf::from(dir);
            for (mode, image) in [("source", &source), ("dag", &dag), ("lod", &lod)] {
                capture(&dir, &format!("compare-{view}-{distance}-{mode}"), image)
                    .expect("comparison PNG");
            }
        }
    }
    assert!(saw_coarse, "a generated LOD level was selected on the GPU");
    eprintln!("{csv}");
    if let Some(dir) = std::env::var_os("ORNIS_MANNEQUIN_CAPTURE_DIR") {
        std::fs::write(PathBuf::from(dir).join("lod-comparison.csv"), &csv)
            .expect("comparison CSV");
    }
}
