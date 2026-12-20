//! Scenes, camera, and lights of the frame A/B (see the crate docs).

use glam::{Mat4, Quat, Vec3};
use ornis_assets::scene::{LightDesc, ShadowCast};
use ornis_core::units::{Degrees, Meters, UnitVec3};
use ornis_render::{InstanceData, MaterialIdx, OpenPBRMaterial, Renderer3D};

/// Render target size.
const FRAME_W: u32 = 640;
pub(super) const FRAME_H: u32 = 360;
/// Grid spacing (m) and instance radius (m).
pub(super) const SPACING: f32 = 3.0;
pub(super) const RADIUS: f32 = 0.5;
/// Camera eye and target: a corner of the grid seen from above.
pub(super) const EYE: [f32; 3] = [-10.0, 15.0, -10.0];
const TARGET: [f32; 3] = [40.0, 0.0, 40.0];

/// Every `MOVER_STRIDE`-th instance moves per frame under
/// [`Motion::Strided`] (1 %).
const MOVER_STRIDE: usize = 100;
/// Contiguous mover blocks per frame under [`Motion::Clustered`].
const MOVER_BLOCKS: usize = 10;

/// Which 1 % of the instances move every frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Motion {
    /// Nothing moves: a static frame rebuilds and writes nothing.
    Static,
    /// Every 100th instance (a rotating stride): the dirty records sit
    /// closer than the cost of one write call, so they merge into one run
    /// over nearly the whole buffer.
    Strided,
    /// [`MOVER_BLOCKS`] contiguous blocks (rotating): a handful of short
    /// runs, the sparse write path.
    Clustered,
}

/// One A/B scene.
#[derive(Debug, Clone, Copy)]
pub(super) struct SceneSpec {
    pub(super) label: &'static str,
    pub(super) count: usize,
    /// Sphere tessellation (segments, rings).
    pub(super) tessellation: (u32, u32),
    pub(super) motion: Motion,
    /// Whether an extra `bvh_audit` block runs past the first audit round.
    pub(super) audit: bool,
    /// Whether the spot and point lights cast shadows too.
    pub(super) all_lights: bool,
    /// Camera far plane (m): bounds the visible share.
    pub(super) far: f32,
    /// Whether one large sphere in front of the camera ([`occluder`])
    /// hides most of the grid the frustum keeps.
    pub(super) occluded: bool,
    /// Meshlets the triangle stream of the `_stream` arms holds (#235):
    /// above the kept meshlets of the scene's `meshlet` arm, so the stream
    /// draws them all (776 bytes each).
    pub(super) stream_room: u32,
    /// Whether the sphere's finest level also gets a cluster DAG (#385):
    /// the scene then runs the `_dag` arms and the arms they are measured
    /// against (`arms::runs`), and reports the DAG's CPU selection.
    pub(super) dag: bool,
    /// Scale of the instances and of the grid's spacing ([`RADIUS`] and
    /// [`SPACING`] times it).
    pub(super) scale: f32,
}

pub(super) const SCENES: [SceneSpec; 8] = [
    SceneSpec {
        label: "vertex",
        count: 1_000_000,
        tessellation: (24, 16),
        motion: Motion::Static,
        audit: false,
        all_lights: false,
        far: 200.0,
        occluded: false,
        stream_room: 65_536,
        dag: false,
        scale: 1.0,
    },
    SceneSpec {
        label: "cpu",
        count: 100_000,
        tessellation: (8, 6),
        motion: Motion::Strided,
        audit: true,
        all_lights: true,
        far: 120.0,
        occluded: false,
        stream_room: 4_096,
        dag: false,
        scale: 1.0,
    },
    SceneSpec {
        label: "cluster",
        count: 100_000,
        tessellation: (8, 6),
        motion: Motion::Clustered,
        audit: false,
        all_lights: false,
        far: 120.0,
        occluded: false,
        stream_room: 4_096,
        dag: false,
        scale: 1.0,
    },
    // #233 M1: the `vertex` view (its footprint fits a quarter of the
    // grid) behind an occluder, so the frustum keeps instances the Hi-Z
    // test can drop.
    SceneSpec {
        label: "occluded",
        count: 250_000,
        tessellation: (24, 16),
        motion: Motion::Static,
        audit: false,
        all_lights: false,
        far: 200.0,
        occluded: true,
        stream_room: 65_536,
        dag: false,
        scale: 1.0,
    },
    // #235 stage 2b: spheres of ~140 narrow meshlets each, so the cone
    // test has back faces to drop; 40 000 instances keep the instance
    // lists (a culler region's room for each meshlet of every level)
    // inside one storage binding.
    SceneSpec {
        label: "dense",
        count: 40_000,
        tessellation: (96, 48),
        motion: Motion::Static,
        audit: false,
        all_lights: false,
        far: 120.0,
        occluded: false,
        stream_room: 131_072,
        dag: false,
        scale: 1.0,
    },
    // #385: the `dense` grid and camera over 64×32 spheres (a DAG of
    // several levels, light enough for lavapipe), drawn through the GPU
    // LOD cut of their cluster DAG against the mesh LOD chain (the
    // `select` line gives the levels the cut takes, 22 to 158 m away).
    SceneSpec {
        label: "dag",
        count: 40_000,
        tessellation: (64, 32),
        motion: Motion::Static,
        audit: false,
        all_lights: false,
        far: 120.0,
        occluded: false,
        stream_room: 65_536,
        dag: true,
        scale: 1.0,
    },
    // The `dag` scene's grid at 8× the size under the same camera (#385
    // step 5d): spheres of 4 m, many of them straddling the frame's
    // edges, where the DAG walk's frustum test of a node drops the parts
    // of the cut outside the frame (`walk queued … found`).
    SceneSpec {
        label: "dag_large",
        count: 4_096,
        tessellation: (64, 32),
        motion: Motion::Static,
        audit: false,
        all_lights: false,
        far: 240.0,
        occluded: false,
        stream_room: 65_536,
        dag: true,
        scale: 8.0,
    },
    // Spheres the size of the frustum over a fine DAG (#385 step 5e): 8 m
    // spheres of 256×128 (about 2400 clusters in 12 levels), the nearest
    // 13 m from the eye, so a near one's cut is fine and mostly outside the
    // frame, and the 171 the frustum keeps make about 400 000 pairs for the
    // pair test, past `AUTO_WALK_PAIRS`, where the walk visits only the
    // instances' cuts. 4096 instances keep the walk's buffer (room for a
    // pair of every slot and cluster) inside the default 128 MiB binding.
    SceneSpec {
        label: "dag_fine",
        count: 4_096,
        tessellation: (256, 128),
        motion: Motion::Static,
        audit: false,
        all_lights: false,
        far: 600.0,
        occluded: false,
        stream_room: 131_072,
        dag: true,
        scale: 16.0,
    },
];

/// The instance indices `motion` moves on frame `step` of `len`
/// instances (1 % of them; ascending).
pub(super) fn movers(motion: Motion, step: usize, len: usize) -> Vec<usize> {
    let phase = step % MOVER_STRIDE;
    match motion {
        Motion::Static => Vec::new(),
        Motion::Strided => (phase..len).step_by(MOVER_STRIDE).collect(),
        Motion::Clustered => {
            let (span, block) = (len / MOVER_BLOCKS, len / MOVER_STRIDE / MOVER_BLOCKS);
            let offset = (phase % (span / block.max(1)).max(1)) * block;
            (0..MOVER_BLOCKS)
                .flat_map(|index| index * span + offset..index * span + offset + block)
                .filter(|&index| index < len)
                .collect()
        }
    }
}

/// Unit-sphere instance of `radius` at `center`.
fn instance_at(center: Vec3, radius: f32) -> InstanceData {
    let model = Mat4::from_scale_rotation_translation(Vec3::splat(radius), Quat::IDENTITY, center);
    InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    }
}

/// `count` instances on a square grid in the `y = 0` plane, the spheres
/// and their spacing `scale` times [`RADIUS`] and [`SPACING`].
pub(super) fn grid(count: usize, scale: f32) -> Vec<InstanceData> {
    let side = (count as f64).sqrt().ceil() as usize;
    let spacing = SPACING * scale;
    (0..count)
        .map(|index| {
            let (x, z) = ((index % side) as f32, (index / side) as f32);
            instance_at(Vec3::new(x * spacing, 0.0, z * spacing), RADIUS * scale)
        })
        .collect()
}

/// Share of the way from [`EYE`] to [`TARGET`] where the occluder stands.
const OCCLUDER_AT: f32 = 0.3;
/// Occluder radius (m).
const OCCLUDER_RADIUS: f32 = 8.0;

/// The occluder of an `occluded` scene: a sphere on the view axis, above
/// the grid, filling the middle of the view.
pub(super) fn occluder() -> InstanceData {
    let eye = Vec3::from_array(EYE);
    let center = eye.lerp(Vec3::from_array(TARGET), OCCLUDER_AT);
    instance_at(center, OCCLUDER_RADIUS)
}

/// Camera from [`EYE`] towards [`TARGET`] with a `far` plane (m).
pub(super) fn camera(far: f32) -> Mat4 {
    let eye = Vec3::from_array(EYE);
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::from_array(TARGET), Vec3::Y);
    let aspect = FRAME_W as f32 / FRAME_H as f32;
    let proj =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), aspect, 0.1, far);
    proj * view
}

/// Shadowed directional key light, plus a shadowed spot and point light
/// inside the camera view when `all` holds.
pub(super) fn lights(all: bool) -> Vec<LightDesc> {
    let unit = |v: Vec3| UnitVec3::normalize(v).expect("non-zero axis");
    let mut lights = vec![LightDesc::Directional {
        direction: unit(Vec3::new(0.4, 0.85, 0.3)),
        intensity: 1.2,
        color: [1.0, 1.0, 1.0],
        shadow: ShadowCast::Enabled,
    }];
    if all {
        lights.push(LightDesc::Spot {
            position: Vec3::new(20.0, 12.0, 20.0),
            direction: unit(Vec3::new(0.2, -1.0, 0.1)),
            intensity: 60.0,
            color: [1.0, 0.9, 0.8],
            range: Meters::new(30.0),
            inner_angle: Degrees::new(20.0),
            outer_angle: Degrees::new(35.0),
            shadow: ShadowCast::Enabled,
        });
        lights.push(LightDesc::Point {
            position: Vec3::new(12.0, 4.0, 15.0),
            intensity: 40.0,
            color: [0.8, 0.9, 1.0],
            range: Meters::new(15.0),
            shadow: ShadowCast::Enabled,
        });
    }
    lights
}

/// A renderer over [`surface_config`] with one gray material, the
/// [`camera`] of `far` uploaded, and [`lights`]`(all_lights)`; returns it
/// with the camera matrix.
pub(super) fn lit_renderer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    far: f32,
    all_lights: bool,
) -> (Renderer3D, Mat4) {
    let renderer = Renderer3D::new(device, &surface_config(), 1);
    let mut gray = OpenPBRMaterial::dielectric();
    gray.base.color_rgb([0.8, 0.8, 0.8]);
    renderer.upload_materials(device, queue, &[gray]);
    let view_proj = camera(far);
    renderer.set_camera(queue, &view_proj.to_cols_array_2d(), EYE);
    renderer.set_lights(queue, [0.05, 0.05, 0.08], &lights(all_lights));
    (renderer, view_proj)
}

fn surface_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: FRAME_W,
        height: FRAME_H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 1,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}
