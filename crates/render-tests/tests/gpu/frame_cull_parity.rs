//! Headless GPU pixel-parity gates for the CPU frame culling of #337
//! ([`Renderer3D::set_frame_culling`]): the camera list of the g-buffer and
//! the per-view caster lists of the shadow pre-pass (2D layers, CSM
//! cascades, cube faces, atlas tiles) must render bit-identical frames to
//! the unculled renderer, through both the linear scan and the BVH. The
//! temporal series adds the TAA jitter, the motion g-buffer pipeline,
//! rotated and sheared instances, an instance crossing the frame edge, a
//! custom mesh drawn next to the shared batch, and mode switches between
//! frames; one matrix entry renders with MSAA (#337 review R2). The
//! shadow LOD gate (#373) renders a two-level sphere whose camera level is
//! the coarse one: with the caster lists at the camera level the frame is
//! the frame of the coarse sphere alone, shadow maps included.

#[allow(dead_code)]
use super::common;

use common::cull_scene::{
    AMBIENT, EYE, FORMAT, FRAME_H, FRAME_W, TARGET, camera_vp, frame_spec, gray_material,
    instance_from, make_instance, render_batch,
};
use common::sized::render_and_readback;
use glam::{Mat4, Quat, Vec3, Vec4};
use ornis_assets::scene::{LightDesc, MaterialDesc, MeshDesc, ShadowCast, TransformDesc};
use ornis_core::units::{Clamped01, Degrees, Meters, UnitVec3};
use ornis_core::{Engine, Metallic};
use ornis_render::{
    AaWiring, AntiAliasMode, Bloom, CullDisengaged, FrameCullStats, FrameCulling, InstanceData,
    LodSelection, MSAA_SAMPLE_COUNT, MaterialIdx, Mesh, PARALLEL_SCAN_CHUNK, RenderContext,
    RenderFrame3D, Renderer3D, SINGLE_SAMPLE_COUNT, ShadowLod, StagedCustomMesh, Technique,
    create_sphere, create_sphere_lods, custom_draw_items, extract_render_data,
    negotiate_sample_count,
};

const TO_LIGHT: [f32; 3] = [0.42, 0.84, 0.3];
const CASTER_DIST: f32 = 9.0;
const FAR_INSTANCES: usize = 60;
/// Spheres per axis of the crowd: 36³ = 46 656 slots in the camera view,
/// so `Auto` keeps more than two parallel scan chunks (#233 review F6).
const CROWD_SIDE: usize = 36;
/// Culling mode of each frame of the temporal series: a mid-series switch
/// from the linear scan to the BVH and on to Auto.
const TAA_SCHEDULE: [FrameCulling; 8] = [
    FrameCulling::Linear,
    FrameCulling::Linear,
    FrameCulling::Linear,
    FrameCulling::Bvh,
    FrameCulling::Bvh,
    FrameCulling::Bvh,
    FrameCulling::Auto,
    FrameCulling::Auto,
];

/// Tessellations of the two-level sphere of the shadow LOD gate (#373);
/// the reference mesh is the second.
const LOD_CHAIN: [(u32, u32); 2] = [(24, 16), (6, 4)];
/// A boundary at a projected size no sphere reaches: every instance gets
/// camera level 1.
const COARSE: LodSelection = LodSelection {
    screen_sizes: [100.0, 0.0, 0.0],
    hysteresis: 0.0,
};

/// One shadow setup of the parity matrix.
#[derive(Debug, Clone, Copy)]
struct Setup {
    /// Fit CSM cascades to the camera (else the legacy directional layer).
    csm: bool,
    /// Route point and spot shadows through the atlas.
    atlas: bool,
    /// Render with 4x MSAA when the adapter supports it.
    msaa: bool,
    /// Render [`crowd`] with a low-poly sphere (else [`scene`]).
    crowd: bool,
}

/// Receiver, in-view neighbour, an off-camera caster on the key-light
/// axis, and a row far outside every camera and light volume.
fn scene() -> Vec<InstanceData> {
    let to_light = Vec3::from_array(TO_LIGHT).normalize();
    let mut instances = vec![
        make_instance(Vec3::ZERO, 1.5),
        make_instance(Vec3::new(2.5, 0.5, -1.0), 1.0),
        make_instance(to_light * CASTER_DIST, 1.2),
        make_instance(Vec3::new(-2.0, 0.6, 1.5), 0.6),
    ];
    for idx in 0..FAR_INSTANCES {
        let x = 60.0 + idx as f32 * 2.5;
        instances.push(make_instance(Vec3::new(x, 0.0, 60.0), 0.9));
    }
    instances
}

/// A dense block of small spheres in front of the camera, slot by slot
/// row-major, then the far row of [`scene`].
fn crowd() -> Vec<InstanceData> {
    let side = CROWD_SIDE;
    let mut instances: Vec<InstanceData> = (0..side.pow(3))
        .map(|index| {
            let (x, y, z) = (index % side, index / side % side, index / side.pow(2));
            let at = Vec3::new(
                x as f32 * 0.16 - 2.8,
                y as f32 * 0.07 - 1.2,
                z as f32 * 0.1 - 1.8,
            );
            make_instance(at, 0.05)
        })
        .collect();
    instances.extend(scene().into_iter().skip(4));
    instances
}

/// [`scene`] plus rotated, non-uniformly scaled, and sheared instances
/// (the oblique bound of the culling sphere) that spin with `frame`, and a
/// mover crossing the left frame edge (motion vectors at the cull border).
fn moving_scene(frame: usize) -> Vec<InstanceData> {
    let mut instances = scene();
    let shear = Mat4::from_cols(Vec4::X, Vec4::new(0.6, 1.0, 0.0, 0.0), Vec4::Z, Vec4::W);
    for (index, x) in [-3.0_f32, -1.0, 1.0, 3.0].into_iter().enumerate() {
        let spin = Quat::from_rotation_y(0.4 * index as f32 + 0.05 * frame as f32);
        let place = Mat4::from_translation(Vec3::new(x, 1.8, -2.0)) * Mat4::from_quat(spin);
        let stretch = Mat4::from_scale(Vec3::new(0.5, 0.8, 0.3));
        instances.push(instance_from(place * shear * stretch));
    }
    let mover = Vec3::new(-7.4 + 0.25 * frame as f32, 0.5, 0.0);
    instances.push(make_instance(mover, 0.7));
    instances
}

/// Shadowed directional key, spot, and point lights.
fn lights() -> [LightDesc; 3] {
    let unit = |v: Vec3| UnitVec3::normalize(v).expect("non-zero axis");
    [
        LightDesc::Directional {
            direction: unit(Vec3::from_array(TO_LIGHT)),
            intensity: 1.2,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Enabled,
        },
        LightDesc::Spot {
            position: Vec3::new(-1.0, 7.0, 2.0),
            direction: unit(Vec3::new(0.1, -1.0, -0.2)),
            intensity: 60.0,
            color: [1.0, 0.9, 0.8],
            range: Meters::new(20.0),
            inner_angle: Degrees::new(20.0),
            outer_angle: Degrees::new(35.0),
            shadow: ShadowCast::Enabled,
        },
        LightDesc::Point {
            position: Vec3::new(1.5, 3.0, 2.5),
            intensity: 40.0,
            color: [0.8, 0.9, 1.0],
            range: Meters::new(15.0),
            shadow: ShadowCast::Enabled,
        },
    ]
}

/// Renders the scene once under `mode` and `setup` with `samples` per
/// pixel.
fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mode: FrameCulling,
    (setup, samples): (Setup, u32),
) -> (Vec<u8>, FrameCullStats) {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), samples);
    renderer.set_frame_culling(mode);
    renderer.set_shadow_atlas(setup.atlas);
    if setup.csm {
        let forward = (Vec3::from_array(TARGET) - Vec3::from_array(EYE)).normalize();
        renderer.set_csm_camera(0.1, 100.0, forward.to_array());
    }
    let (instances, (sectors, stacks)) = match setup.crowd {
        true => (crowd(), (6, 4)),
        false => (scene(), (24, 16)),
    };
    let mesh = create_sphere(device, 1.0, sectors, stacks);
    renderer.upload_materials(device, queue, &[gray_material()]);
    let pixels = render_batch(device, queue, &renderer, (&instances, &mesh, &lights()));
    (pixels, renderer.frame_cull_stats())
}

/// Asserts both culling modes reproduce the unculled frame of `setup`.
fn assert_parity(setup: Setup) {
    // `ORNIS_REQUIRE_GPU=1` (CI) turns a missing adapter into a failure.
    let Some((adapter, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let samples = match setup.msaa {
        true => negotiate_sample_count(&adapter, MSAA_SAMPLE_COUNT),
        false => SINGLE_SAMPLE_COUNT,
    };
    let (unculled, off_stats) = render(&device, &queue, FrameCulling::Off, (setup, samples));
    assert_eq!(off_stats, FrameCullStats::default(), "off mode never culls");
    for mode in [FrameCulling::Linear, FrameCulling::Bvh] {
        let (culled, stats) = render(&device, &queue, mode, (setup, samples));
        assert_eq!(stats.bvh, mode == FrameCulling::Bvh, "{setup:?} {mode:?}");
        assert!(stats.views >= 2, "camera plus shadow views: {stats:?}");
        // Wide CSM cascades may still reach the far row; every other view
        // (camera, legacy layer, spot, point faces, atlas tiles) drops it.
        let leaving = if setup.csm { 2 } else { stats.views };
        assert!(
            stats.culled >= FAR_INSTANCES * leaving,
            "the far row leaves the views: {stats:?}"
        );
        assert!(culled == unculled, "{setup:?} {mode:?}: pixels differ");
    }
}

#[test]
fn gpu_parity_layer_and_cube_caster_lists_render_bit_identical_pixels() {
    assert_parity(Setup {
        csm: false,
        atlas: false,
        msaa: false,
        crowd: false,
    });
}

#[test]
fn gpu_parity_csm_caster_lists_render_bit_identical_pixels() {
    assert_parity(Setup {
        csm: true,
        atlas: false,
        msaa: false,
        crowd: false,
    });
}

#[test]
fn gpu_parity_atlas_caster_lists_render_bit_identical_pixels() {
    assert_parity(Setup {
        csm: false,
        atlas: true,
        msaa: false,
        crowd: false,
    });
}

#[test]
fn gpu_parity_msaa_camera_and_caster_lists_render_bit_identical_pixels() {
    assert_parity(Setup {
        csm: true,
        atlas: true,
        msaa: true,
        crowd: false,
    });
}

#[test]
fn gpu_parity_auto_past_two_scan_chunks_renders_bit_identical_pixels() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let setup = Setup {
        csm: false,
        atlas: false,
        msaa: false,
        crowd: true,
    };
    let (unculled, _) = render(
        &device,
        &queue,
        FrameCulling::Off,
        (setup, SINGLE_SAMPLE_COUNT),
    );
    let (culled, stats) = render(
        &device,
        &queue,
        FrameCulling::Auto,
        (setup, SINGLE_SAMPLE_COUNT),
    );
    assert!(stats.listed >= 2 * PARALLEL_SCAN_CHUNK, "{stats:?}");
    assert!(stats.culled >= FAR_INSTANCES * stats.views, "{stats:?}");
    assert!(
        culled == unculled,
        "Auto past two scan chunks: pixels differ"
    );
}

#[test]
fn gpu_parity_culling_drops_casters_without_dropping_the_off_camera_shadow() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let setup = Setup {
        csm: false,
        atlas: false,
        msaa: false,
        crowd: false,
    };
    let (_, stats) = render(
        &device,
        &queue,
        FrameCulling::Bvh,
        (setup, SINGLE_SAMPLE_COUNT),
    );
    let slots = scene().len();
    // Camera, one directional layer, one spot layer, six point faces.
    assert_eq!(stats.views, 9, "{stats:?}");
    assert_eq!(stats.slots, slots);
    assert_eq!(stats.listed + stats.culled, slots * stats.views);
    assert_eq!(
        (stats.camera.views, stats.shadow.views),
        (1, 8),
        "{stats:?}"
    );
    let camera = stats.camera.listed + stats.camera.culled;
    assert_eq!(camera, slots, "the camera view counts every slot once");
    assert!(stats.sync.is_some(), "the BVH synced with the upload");
}

/// One static custom triangle (not unit-bounded) in front of the spheres,
/// staged through the production path: it draws through its own call,
/// never through a slot list.
fn custom_triangle(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
) -> Vec<StagedCustomMesh> {
    let mut engine = Engine::new();
    let store = engine.world_mut().store_mut().expect("store");
    let entity = store.create_entity();
    store.insert(entity, TransformDesc::IDENTITY);
    let positions = vec![[-3.0, 0.3, 1.5], [3.0, 0.3, 1.5], [0.0, 3.2, 1.5]];
    let indices = vec![0, 1, 2];
    store.insert(entity, MeshDesc::Custom { positions, indices });
    let material = MaterialDesc::Dielectric {
        base_color: [0.8, 0.6, 0.4],
        roughness: Clamped01::new(0.5),
        emission: [0.0, 0.0, 0.0],
        metallic: Metallic::new(0.0),
    };
    store.insert(entity, material);
    let upload = extract_render_data(engine.world().store().expect("store"));
    assert_eq!(upload.custom_meshes.len(), 1, "one custom entry");
    renderer.stage_custom_meshes(device, queue, &upload.custom_meshes)
}

/// One frame of the temporal series through the full TAA frame graph.
struct TaaFrame<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    renderer: &'a Renderer3D,
    mesh: &'a Mesh,
    /// Custom entries drawn after the shared batch's slots.
    customs: &'a [StagedCustomMesh],
}

impl TaaFrame<'_> {
    /// Uploads frame `frame` of [`moving_scene`] (plus the custom entries'
    /// records after it) under `mode` and renders it through `plan`.
    fn render(
        &self,
        plan: &mut RenderFrame3D,
        frame: usize,
        mode: FrameCulling,
    ) -> (Vec<u8>, FrameCullStats) {
        let (device, queue, renderer) = (self.device, self.queue, self.renderer);
        if renderer.frame_culling() != mode {
            renderer.set_frame_culling(mode);
        }
        let mut instances = moving_scene(frame);
        let count = instances.len() as u32;
        let gray = MaterialIdx::from_raw(0);
        instances.extend(self.customs.iter().map(|entry| InstanceData {
            material_index: gray,
            ..entry.instance
        }));
        renderer.upload_instances(device, queue, &instances);
        renderer.set_camera(queue, &camera_vp().to_cols_array_2d(), EYE);
        renderer.set_lights(queue, AMBIENT, &lights());
        let items = custom_draw_items(self.customs, count);
        let pixels = render_and_readback(device, queue, &frame_spec(), |encoder, target| {
            let context = RenderContext {
                device,
                queue,
                encoder,
                target,
            };
            plan.render_with_custom(context, renderer, self.mesh, count, &items);
        });
        (pixels, renderer.frame_cull_stats())
    }
}

/// Renders [`TAA_SCHEDULE`]'s frames with TAA, every frame under `mode`
/// (`None`: the schedule's mode of that frame).
fn render_taa_series(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mode: Option<FrameCulling>,
) -> Vec<(Vec<u8>, FrameCullStats)> {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), 1);
    renderer.set_anti_alias(AntiAliasMode::Taa);
    renderer.upload_materials(device, queue, &[gray_material()]);
    let mesh = create_sphere(device, 1.0, 24, 16);
    let customs = custom_triangle(device, queue, &renderer);
    let mut plan = RenderFrame3D::new_with_aa(
        FORMAT,
        (FRAME_W, FRAME_H),
        Technique::Hybrid,
        Bloom::Off,
        AaWiring::new(AntiAliasMode::Taa),
    );
    let frame = TaaFrame {
        device,
        queue,
        renderer: &renderer,
        mesh: &mesh,
        customs: &customs,
    };
    TAA_SCHEDULE
        .iter()
        .enumerate()
        .map(|(index, &scheduled)| frame.render(&mut plan, index, mode.unwrap_or(scheduled)))
        .collect()
}

#[test]
fn gpu_parity_taa_motion_and_mode_switches_render_bit_identical_pixels() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let unculled = render_taa_series(&device, &queue, Some(FrameCulling::Off));
    let culled = render_taa_series(&device, &queue, None);
    let frames = unculled.iter().zip(&culled).zip(TAA_SCHEDULE);
    for (index, (((off, _), (pixels, stats)), mode)) in frames.enumerate() {
        assert_eq!(
            stats.bvh,
            mode == FrameCulling::Bvh,
            "frame {index}: {stats:?}"
        );
        assert_eq!(stats.disengaged, None, "frame {index}: {stats:?}");
        assert!(stats.culled >= FAR_INSTANCES, "frame {index}: {stats:?}");
        assert!(pixels == off, "frame {index} ({mode:?}): pixels differ");
    }
    let jittered = unculled
        .windows(2)
        .skip(2)
        .any(|pair| pair[0].0 != pair[1].0);
    assert!(jittered, "the TAA series must change between frames");
}

#[test]
fn gpu_parity_non_unit_mesh_reports_why_culling_stays_off() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let renderer = Renderer3D::new(&device, &frame_spec().surface_config(), 1);
    renderer.set_frame_culling(FrameCulling::Bvh);
    renderer.upload_materials(&device, &queue, &[gray_material()]);
    let mesh = create_sphere(&device, 2.0, 24, 16);
    render_batch(&device, &queue, &renderer, (&scene(), &mesh, &lights()));
    let stats = renderer.frame_cull_stats();
    assert_eq!(stats.disengaged, Some(CullDisengaged::NonUnitMesh));
    assert_eq!(stats.views, 0, "{stats:?}");
}

/// Renders [`scene`] under `setup` through the linear scan with the
/// two-level [`LOD_CHAIN`] sphere at camera level 1 ([`COARSE`]) and the
/// shadow levels of `shadow`; `None` renders the coarse sphere alone,
/// without LOD selection.
fn render_lod(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    setup: Setup,
    shadow: Option<ShadowLod>,
) -> (Vec<u8>, FrameCullStats) {
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), 1);
    renderer.set_frame_culling(FrameCulling::Linear);
    renderer.set_shadow_atlas(setup.atlas);
    if setup.csm {
        let forward = (Vec3::from_array(TARGET) - Vec3::from_array(EYE)).normalize();
        renderer.set_csm_camera(0.1, 100.0, forward.to_array());
    }
    let (sectors, stacks) = LOD_CHAIN[1];
    let mesh = match shadow {
        Some(policy) => {
            renderer.set_lod_selection(COARSE);
            renderer.set_shadow_lod(policy);
            create_sphere_lods(device, 1.0, &LOD_CHAIN)
        }
        None => create_sphere(device, 1.0, sectors, stacks),
    };
    renderer.upload_materials(device, queue, &[gray_material()]);
    let pixels = render_batch(device, queue, &renderer, (&scene(), &mesh, &lights()));
    (pixels, renderer.frame_cull_stats())
}

#[test]
fn gpu_parity_shadow_lod_draws_the_camera_level_into_every_shadow_view() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let setups = [(false, false), (true, true)].map(|(csm, atlas)| Setup {
        csm,
        atlas,
        msaa: false,
        crowd: false,
    });
    for setup in setups {
        let (reference, _) = render_lod(&device, &queue, setup, None);
        let (camera, stats) = render_lod(&device, &queue, setup, Some(ShadowLod::Camera));
        assert!(
            stats.camera.listed > 0 && stats.lod_listed[1] == stats.camera.listed,
            "every listed instance draws level 1: {setup:?} {stats:?}"
        );
        assert!(
            stats.shadow.listed > 0 && stats.shadow_lod_listed[1] == stats.shadow.listed,
            "every caster draws level 1: {setup:?} {stats:?}"
        );
        assert!(
            camera == reference,
            "{setup:?}: camera-level shadows differ"
        );
        // Level 0 casters around level 1 surfaces: the surfaces fall into
        // their own shadow, the mismatch #373 removes.
        let (full, stats) = render_lod(&device, &queue, setup, Some(ShadowLod::Full));
        assert_eq!(stats.shadow_lod_listed, [0; 4], "{setup:?}");
        assert!(full != reference, "{setup:?}: level 0 shadows must differ");
    }
}
