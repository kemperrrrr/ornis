//! Two static mannequin primitives into one colour and depth buffer.
//!
//! The second shared batch uses a test-only loaded g-buffer pass; production
//! still accepts just one shared mesh/DAG. This probes the actual GPU DAG
//! draws, not automatic model integration or animated/skinned geometry.

use std::path::{Path, PathBuf};

use glam::{Mat4, Vec3};
use ornis_assets::{AssetServer, Model, cluster_dag::ClusterDag};

use super::indirect_draw_gpu::offscreen_frame;
use super::mannequin_dag_gpu::{normalization, primitive_gpu};
use super::meshlet_draw_gpu::lit_renderer;
use super::{InstanceData, MaterialIdx, MeshletDrawStatus, Renderer3D, test_util};
use crate::gpu_culling::LevelRanges;
use crate::mesh::Mesh;
use crate::meshlet_cull::DagWalkMode;

const WIDTH: usize = 320;
const HEIGHT: usize = 180;

/// Two high-contrast diagnostic materials, not the source glTF materials.
pub(super) fn materials() -> [ornis_core::OpenPBRMaterial; 2] {
    [[0.9, 0.04, 0.04], [0.04, 0.04, 0.9]].map(|color| {
        let mut material = ornis_core::OpenPBRMaterial::dielectric();
        material.base.color_rgb(color);
        material.specular.roughness(0.8);
        material
    })
}

/// Normalize and upload the two fixture parts once for both joint probes.
pub(super) fn joint_geometry(
    device: &wgpu::Device,
    model: &Model,
) -> ((Vec3, f32), [Mesh; 2], [ClusterDag; 2]) {
    assert_eq!(model.primitives.len(), 2);
    let norm = normalization(model);
    let [(mesh0, dag0), (mesh1, dag1)] =
        std::array::from_fn(|i| primitive_gpu(device, &model.primitives[i], norm));
    (norm, [mesh0, mesh1], [dag0, dag1])
}

/// View matrix and projected unit-sphere size for the forced LOD thresholds.
pub(super) fn joint_camera(direction: Vec3, distance: f32, fov: f32) -> (Vec3, Mat4, f32) {
    let eye = direction * distance;
    let projection =
        glam::camera::rh::proj::directx::perspective(fov.to_radians(), 16.0 / 9.0, 0.1, 100.0);
    let vp = projection * glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
    (eye, vp, projection.y_axis.y / distance)
}

/// Which path submits both parts of the test-only joint frame.
#[derive(Clone, Copy)]
pub(super) enum JointMode {
    Source,
    Dag(DagWalkMode),
    Lod,
}

/// Upload and arm each part before recording a joint test frame.
pub(super) fn stage_joint(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderers: &[Renderer3D; 2],
    meshes: &[Mesh; 2],
    vp: Mat4,
    mode: JointMode,
) {
    for (index, renderer) in renderers.iter().enumerate() {
        let instance = InstanceData {
            model_matrix: Mat4::IDENTITY,
            normal_matrix: Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(index as u32),
        };
        renderer.upload_instances(device, queue, &[instance]);
        if let JointMode::Dag(walk) = mode {
            renderer.set_meshlet_dag_walk(walk);
        }
        if !matches!(mode, JointMode::Source) {
            renderer.stage_batch_inputs(vp, 1);
            renderer.prepare_indirect_batch(
                device,
                queue,
                LevelRanges::of(&meshes[index]),
                &meshes[index],
            );
            assert!(
                renderer.indirect_batch_ready(),
                "part {index}: indirect fallback"
            );
        }
    }
}

/// Record the two g-buffer passes on one shared target, including GPU culling.
pub(super) fn draw_joint(
    (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
    targets: &super::GbufferTargets<'_>,
    (renderers, meshes): (&[Renderer3D; 2], &[Mesh; 2]),
    mode: JointMode,
) {
    if matches!(mode, JointMode::Source) {
        renderers[0].render_gbuffer(device, encoder, targets, &meshes[0], 1);
    } else {
        renderers[0].render_gbuffer_with_custom(device, encoder, targets, &meshes[0], 1, &[]);
    }
    assert!(
        renderers[1].append_test_batch(
            device,
            encoder,
            targets,
            &meshes[1],
            !matches!(mode, JointMode::Source),
            matches!(mode, JointMode::Dag(_)),
        ),
        "part 1: appended draw failed"
    );
    if let JointMode::Dag(walk) = mode {
        for (index, renderer) in renderers.iter().enumerate() {
            assert_eq!(
                renderer.meshlet_draw_status(),
                MeshletDrawStatus::Drawn,
                "part {index}"
            );
            assert_eq!(
                renderer.meshlet_dag_walked(),
                walk == DagWalkMode::Walk,
                "part {index}"
            );
        }
    }
}

/// A joint composite image; the timed probe calls stage/draw without readback.
pub(super) fn joint_frame(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    renderers: &[Renderer3D; 2],
    meshes: &[Mesh; 2],
    vp: Mat4,
    mode: JointMode,
) -> Vec<u8> {
    stage_joint((device, queue), renderers, meshes, vp, mode);
    offscreen_frame(device, queue, &renderers[0], |encoder, targets| {
        draw_joint((device, encoder), targets, (renderers, meshes), mode);
    })
}

/// Classifies a reference pixel against a truly empty frame, not its alpha.
pub(super) fn class(pixel: &[u8], empty: &[u8]) -> u8 {
    if pixel[..3] == empty[..3] {
        0
    } else if pixel[0] > pixel[2].saturating_add(8) {
        1
    } else if pixel[2] > pixel[0].saturating_add(8) {
        2
    } else {
        3
    }
}

/// Reports silhouette changes and holes at source red/blue boundaries.
/// This is a pixel probe, not a proof against subpixel cracks.
fn compare(source: &[u8], dag: &[u8], empty: &[u8], distance: f32) {
    let labels: Vec<_> = source
        .chunks_exact(4)
        .zip(empty.chunks_exact(4))
        .map(|(pixel, background)| class(pixel, background))
        .collect();
    let dag_labels: Vec<_> = dag
        .chunks_exact(4)
        .zip(empty.chunks_exact(4))
        .map(|(pixel, background)| class(pixel, background))
        .collect();
    for material in [1, 2] {
        assert!(
            labels.contains(&material),
            "distance {distance}: source material {material} invisible"
        );
        assert!(
            dag_labels.contains(&material),
            "distance {distance}: DAG material {material} invisible"
        );
    }
    let mut seam = 0;
    let mut seam_holes = 0;
    for y in 1..HEIGHT - 1 {
        for x in 1..WIDTH - 1 {
            let i = y * WIDTH + x;
            let label = labels[i];
            if (label == 1 || label == 2)
                && [i - 1, i + 1, i - WIDTH, i + WIDTH]
                    .into_iter()
                    .any(|n| labels[n] == 3 - label)
            {
                seam += 1;
                seam_holes += usize::from(dag_labels[i] == 0);
            }
        }
    }
    assert!(
        seam > 0,
        "distance {distance}: no visible source material boundary"
    );
    let missing = labels
        .iter()
        .zip(&dag_labels)
        .filter(|(s, d)| **s != 0 && **d == 0)
        .count();
    let added = labels
        .iter()
        .zip(&dag_labels)
        .filter(|(s, d)| **s == 0 && **d != 0)
        .count();
    eprintln!(
        "mannequin joint distance={distance} source_seam_pixels={seam} seam_background_pixels={seam_holes} missing_pixels={missing} added_pixels={added}"
    );
    // A generous image-space guard against a visibly open seam; exact masks
    // are not expected from independently simplified DAG cuts.
    assert!(
        seam_holes <= seam / 10 + 2,
        "distance {distance}: {seam_holes}/{seam} seam pixels became background"
    );
}

/// Optional local captures; CI does not write files by default.
pub(super) fn capture(
    directory: &Path,
    name: &str,
    pixels: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(directory)?;
    let file = std::fs::File::create(directory.join(format!("{name}.png")))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), WIDTH as u32, HEIGHT as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(pixels)?;
    Ok(())
}

#[test]
fn gpu_parity_mannequin_joint_dag_seam() {
    let Some((device, queue)) = test_util::try_device() else {
        return;
    };
    let mut assets = AssetServer::new();
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let id = assets.load_gltf_file(&path).expect("mannequin");
    let model = assets.model(id).expect("model");
    assert_eq!(model.primitives[0].node, model.primitives[1].node);
    let (_, meshes, dags) = joint_geometry(&device, model);
    let renderers = std::array::from_fn(|_| {
        let renderer = lit_renderer(&device, &queue);
        renderer.upload_materials(&device, &queue, &materials());
        renderer.set_indirect_draw(true);
        renderer.set_meshlet_culling(true);
        renderer.set_meshlet_pixel_culling(false);
        renderer
    });
    for (renderer, (mesh, dag)) in renderers.iter().zip(meshes.iter().zip(&dags)) {
        assert!(renderer.set_shared_cluster_dag(&device, mesh, dag));
    }
    let projection =
        glam::camera::rh::proj::directx::perspective(55.0_f32.to_radians(), 16.0 / 9.0, 0.1, 100.0);
    for distance in [2.0_f32, 4.0, 8.0] {
        let eye = Vec3::new(0.0, 0.0, distance);
        let vp = projection * glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        for renderer in &renderers {
            renderer.set_camera(&queue, &vp.to_cols_array_2d(), eye.to_array());
        }
        let source = joint_frame(
            (&device, &queue),
            &renderers,
            &meshes,
            vp,
            JointMode::Source,
        );
        let flat = joint_frame(
            (&device, &queue),
            &renderers,
            &meshes,
            vp,
            JointMode::Dag(DagWalkMode::Flat),
        );
        let walk = joint_frame(
            (&device, &queue),
            &renderers,
            &meshes,
            vp,
            JointMode::Dag(DagWalkMode::Walk),
        );
        if let Some(dir) = std::env::var_os("ORNIS_MANNEQUIN_CAPTURE_DIR") {
            let dir = PathBuf::from(dir);
            capture(&dir, &format!("source-{distance}"), &source).expect("source PNG");
            capture(&dir, &format!("flat-{distance}"), &flat).expect("flat PNG");
            capture(&dir, &format!("walk-{distance}"), &walk).expect("walk PNG");
        }
        assert!(flat == walk, "distance {distance}: flat/walk differ");
        let empty = offscreen_frame(&device, &queue, &renderers[0], |encoder, targets| {
            renderers[0].render_gbuffer(&device, encoder, targets, &meshes[0], 0);
        });
        compare(&source, &walk, &empty, distance);
    }
}
