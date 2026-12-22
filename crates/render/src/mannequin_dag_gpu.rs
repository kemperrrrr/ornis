//! Headless shared-batch DAG probe of the starter mannequin (#385).
//!
//! Each source material primitive is rendered separately: the shared batch
//! currently holds only one mesh/DAG. Positions are uniformly normalized
//! together into the unit sphere required by the instance culler; node and
//! skeleton transforms, skinning, textures, and the material seam are not
//! tested. This is not a test of the animated mannequin or of ordinary LOD.

use std::path::PathBuf;

use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::{ClusterDag, DagAttributes};
use ornis_assets::{AssetServer, Model, ModelPrimitive};
use wgpu::util::DeviceExt;

use super::indirect_draw_gpu::{offscreen_frame, surface_config};
use super::meshlet_dag_gpu::frame_under;
use super::{InstanceData, MaterialIdx, MeshletDrawStatus, Renderer3D, test_util};
use crate::mesh::{MESH_VERTEX_USAGE, Mesh, Vertex};
use crate::meshlet_cull::DagWalkMode;

/// Common translation and scale preserve the two source primitives' layout.
fn normalization(model: &Model) -> (Vec3, f32) {
    let points = model.primitives.iter().flat_map(|p| &p.mesh.positions);
    let (min, max) = points.clone().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(min, max), p| (min.min(Vec3::from(*p)), max.max(Vec3::from(*p))),
    );
    let center = (min + max) * 0.5;
    let radius = points
        .map(|p| (Vec3::from(*p) - center).length())
        .fold(0.0_f32, f32::max);
    assert!(radius.is_finite() && radius > 0.0);
    (center, radius * 1.001)
}

/// The same normalized positions back both the batch vertex buffer and DAG.
fn primitive_gpu(
    device: &wgpu::Device,
    primitive: &ModelPrimitive,
    (center, radius): (Vec3, f32),
) -> (Mesh, ClusterDag) {
    let source = &primitive.mesh;
    let normals = source.normals.as_ref().expect("fixture normals");
    let uvs = source.uvs.as_ref().expect("fixture UVs");
    let positions: Vec<_> = source
        .positions
        .iter()
        .map(|p| ((Vec3::from(*p) - center) / radius).to_array())
        .collect();
    let vertices: Vec<_> = positions
        .iter()
        .enumerate()
        .map(|(index, &position)| Vertex {
            position,
            normal: normals[index],
            uv: uvs[index],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
        })
        .collect();
    let mesh = Mesh {
        vertex_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mannequin static vertices"),
            contents: bytemuck::cast_slice(&vertices),
            usage: MESH_VERTEX_USAGE,
        }),
        index_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mannequin static indices"),
            contents: bytemuck::cast_slice(&source.indices),
            usage: wgpu::BufferUsages::INDEX,
        }),
        num_indices: source.indices.len() as u32,
        vertex_count: vertices.len() as u32,
        bounding_radius: 1.0,
        lods: vec![],
    };
    let attributes = DagAttributes {
        normals: Some(normals),
        uvs: Some(uvs),
    };
    let dag = ClusterDag::build_with_attributes(&positions, &source.indices, &attributes);
    (mesh, dag)
}

/// One directional light and one neutral material isolate geometry from the
/// source material/texture pipeline.
fn renderer(device: &wgpu::Device, queue: &wgpu::Queue) -> Renderer3D {
    let renderer = Renderer3D::new(device, &surface_config(), 1);
    let mut material = ornis_core::OpenPBRMaterial::dielectric();
    material.base.color_rgb([0.8, 0.8, 0.8]);
    material.specular.roughness(0.5);
    renderer.upload_materials(device, queue, &[material]);
    let light = ornis_assets::scene::LightDesc::Directional {
        direction: ornis_core::units::UnitVec3::normalize(Vec3::new(0.42, 0.84, 0.3))
            .expect("non-zero light"),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ornis_assets::scene::ShadowCast::Disabled,
    };
    renderer.set_lights(queue, [0.05, 0.05, 0.08], &[light]);
    renderer.set_indirect_draw(true);
    renderer.set_meshlet_culling(true);
    renderer.set_meshlet_pixel_culling(false);
    renderer
}

#[test]
fn gpu_parity_mannequin_raw_dag_flat_and_walk() {
    let Some((device, queue)) = test_util::try_device() else {
        return;
    };
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let mut assets = AssetServer::new();
    let id = assets.load_gltf_file(&path).expect("load mannequin");
    let model = assets.model(id).expect("imported model");
    assert_eq!(model.primitives.len(), 2);
    assert!(!model.skins.is_empty());
    let normalization = normalization(model);
    let renderer = renderer(&device, &queue);
    let instance = InstanceData {
        model_matrix: Mat4::IDENTITY,
        normal_matrix: Mat4::IDENTITY,
        material_index: MaterialIdx::from_raw(0),
    };
    let projection =
        glam::camera::rh::proj::directx::perspective(55.0_f32.to_radians(), 16.0 / 9.0, 0.1, 100.0);
    for (index, primitive) in model.primitives.iter().enumerate() {
        assert!(primitive.mesh.joints.is_some() && primitive.mesh.weights.is_some());
        let (mesh, dag) = primitive_gpu(&device, primitive, normalization);
        assert!(renderer.set_shared_cluster_dag(&device, &mesh, &dag));
        for distance in [2.0_f32, 4.0, 8.0] {
            let eye = Vec3::new(0.0, 0.0, distance);
            let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
            let vp = projection * view;
            renderer.set_camera(&queue, &vp.to_cols_array_2d(), eye.to_array());
            let mut frames = Vec::new();
            for (mode, walked) in [(DagWalkMode::Flat, false), (DagWalkMode::Walk, true)] {
                renderer.set_meshlet_dag_walk(mode);
                let pixels = frame_under((&device, &queue), &renderer, (&mesh, &[instance]), vp);
                assert_eq!(
                    renderer.meshlet_draw_status(),
                    MeshletDrawStatus::Drawn,
                    "primitive {index}, distance {distance}: meshlet fallback"
                );
                assert_eq!(
                    renderer.meshlet_dag_walked(),
                    walked,
                    "primitive {index}, distance {distance}: walk fallback"
                );
                frames.push(pixels);
            }
            // An actual empty g-buffer frame, rather than a corner pixel or
            // alpha channel: lighting and composite can paint the background.
            let empty = offscreen_frame(&device, &queue, &renderer, |encoder, g| {
                renderer.render_gbuffer(&device, encoder, g, &mesh, 0);
            });
            let foreground = frames[0]
                .chunks_exact(4)
                .zip(empty.chunks_exact(4))
                .filter(|(pixel, background)| pixel[..3] != background[..3])
                .count();
            assert!(
                foreground > 0,
                "primitive {index}, distance {distance}: empty frame"
            );
            assert!(
                frames[0] == frames[1],
                "primitive {index}, distance {distance}: flat/walk pixels"
            );
            eprintln!(
                "mannequin raw primitive={index} distance={distance} foreground_pixels={foreground} flat_walk_equal=true"
            );
        }
    }
}
