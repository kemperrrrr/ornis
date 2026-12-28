//! X2 (S5e) gate: the GPU mesh as its own resource — re-creation follows
//! the `MeshDesc` lane (`max_mesh_params`, the same canon as the oracle
//! snapshot: complete entities only, (32, 24) floor), probed across
//! scenes with different tessellation. Runs headless — on CI via
//! lavapipe, locally on any adapter; skipped when no adapter is found.
//! The scene and harness live in `common` (shared with the pixel gates).

// The harness is shared across the gate binaries; this gate uses only
// the device part of it.
#[allow(dead_code)]
use super::common;

use std::sync::Mutex;

use ornis_assets::scene::{
    CameraDesc, CameraProjection, EntityDesc, MaterialDesc, MeshDesc, Scene, TransformDesc,
};
use ornis_core::units::{Clamped01, PositiveF32};
use ornis_render::RenderWorld;
use ornis_render::gpu_resources::{GpuDevice, GpuMesh, install_render_mesh};
use ornis_render::mesh::{create_sphere, create_sphere_lods, sphere_lod_chain};

/// A probe scene with one dielectric sphere per requested tessellation.
fn probe_scene(tessellations: &[(u32, u32)]) -> Scene {
    Scene {
        name: "mesh probe".into(),
        entities: tessellations
            .iter()
            .map(|&(segments, rings)| EntityDesc {
                name: "sphere".into(),
                transform: TransformDesc::IDENTITY,
                mesh: MeshDesc::Sphere {
                    radius: PositiveF32::expect_valid(1.0),
                    segments,
                    rings,
                },
                material: MaterialDesc::Dielectric {
                    base_color: [0.8, 0.2, 0.2],
                    roughness: Clamped01::new(0.4),
                    emission: [0.0, 0.0, 0.0],
                    metallic: ornis_core::Metallic::new(0.0),
                },
                mesh_attributes: None,
                material_images: None,
                ..EntityDesc::default()
            })
            .collect(),
        lights: Vec::new(),
        camera: CameraDesc {
            position: glam::Vec3::new(0.0, 2.5, 9.0),
            target: glam::Vec3::ZERO,
            up: ornis_core::units::UnitVec3::Y,
            fov: ornis_core::units::Degrees::new(60.0),
            near: ornis_core::units::Meters::new(0.1),
            far: ornis_core::units::Meters::new(100.0),
            projection: CameraProjection::Perspective,
            ..CameraDesc::default()
        },
        ambient: [0.1, 0.1, 0.1],
        ..Scene::default()
    }
}

/// The mesh resource state: `(segments, rings, vertex_count, num_indices)`.
fn mesh_state(world: &RenderWorld) -> (u32, u32, u32, u32) {
    let mesh = world
        .engine()
        .world()
        .resources()
        .get::<Mutex<GpuMesh>>()
        .expect("gpu mesh resource")
        .lock()
        .expect("gpu mesh lock");
    (
        mesh.params.0,
        mesh.params.1,
        mesh.mesh.vertex_count,
        mesh.mesh.num_indices,
    )
}

#[test]
fn mesh_resource_follows_tessellation_lane() {
    common::with_headless_scene(|scene| {
        let device = &scene.device;
        let mut world = RenderWorld::from_scene(&probe_scene(&[(48, 32)]));
        let _ = world
            .engine_mut()
            .world_mut()
            .insert(GpuDevice(device.clone()));
        // Start at the floor tessellation — the probe scenes must move it.
        let initial = GpuMesh {
            mesh: create_sphere(device, 1.0, 32, 24),
            params: (32, 24),
        };
        install_render_mesh(world.engine_mut(), initial);
        world.run_frame(0.0);

        let (segments, rings, vertices, indices) = mesh_state(&world);
        assert_eq!((segments, rings), (48, 32), "X2: params follow the lane");
        // #126: the mesh carries its LOD chain; level 0 is the plain sphere.
        let reference = create_sphere_lods(device, 1.0, &sphere_lod_chain((48, 32)));
        assert_eq!(vertices, reference.vertex_count);
        assert_eq!(indices, create_sphere(device, 1.0, 48, 32).num_indices);

        // A coarser scene joins — the max (and the mesh) stays.
        world.replace_scene(&probe_scene(&[(48, 32), (16, 12)]));
        world.run_frame(0.0);
        assert_eq!(mesh_state(&world), (48, 32, vertices, indices));

        // A finer scene — the mesh is re-created.
        world.replace_scene(&probe_scene(&[(48, 32), (16, 12), (64, 40)]));
        world.run_frame(0.0);
        let (segments, rings, vertices, indices) = mesh_state(&world);
        assert_eq!((segments, rings), (64, 40));
        // #126: the mesh carries its LOD chain; level 0 is the plain sphere.
        let reference = create_sphere_lods(device, 1.0, &sphere_lod_chain((64, 40)));
        assert_eq!(vertices, reference.vertex_count);
        assert_eq!(indices, create_sphere(device, 1.0, 64, 40).num_indices);
    });
}
