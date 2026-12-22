//! S5b bench: sequential vs parallel command recording, CPU side.
//!
//! Parallel recording optimizes the CPU side of the frame (command recording
//! into encoders) — that is what we measure: both paths pay the same
//! submit; render() without poll. Headless adapter (lavapipe on CI): numbers
//! show the relative difference between recording paths on one machine, not
//! the absolute frame cost on a discrete GPU.
//!
//! Compile-checked by the gate; manual run:
//!   cargo bench -p ornis-render --bench recording_bench

use criterion::{Criterion, criterion_group, criterion_main};
use glam::{Mat4, Vec3};
use ornis_assets::scene::ShadowCast;
use ornis_render::render_backend::RenderContext;
use ornis_render::{
    Bloom, InstanceData, MaterialIdx, OpenPBRMaterial, RenderFrame3D, Renderer3D, Technique,
};

const SIZE: u32 = 256;
/// Sphere mesh longitude segments.
const SPHERE_LONGITUDES: u32 = 16;
/// Sphere mesh latitude segments.
const SPHERE_LATITUDES: u32 = 12;
/// Dielectric base color for the bench material.
const BASE_COLOR: [f32; 3] = [0.8, 0.4, 0.2];
/// Scene ambient RGB (flat grey fill).
const AMBIENT: [f32; 3] = [0.1, 0.1, 0.1];
/// Directional light direction (world space).
const LIGHT_DIR: [f32; 3] = [0.3, -1.0, 0.5];
/// Camera eye distance along +Z.
const CAMERA_Z: f32 = 3.0;
/// Vertical FOV in degrees.
const FOV_DEG: f32 = 60.0;
/// Perspective near plane.
const NEAR: f32 = 0.1;
/// Perspective far plane.
const FAR: f32 = 10.0;
/// Default dielectric specular roughness for the bench material.
const DEFAULT_ROUGHNESS: f32 = 0.5;

/// Point lights of the cluster bench scene (#306 phase 6): the scale target
/// of the clustered path.
const CLUSTER_LIGHTS: u32 = 1000;
/// Light-grid columns; rows follow from [`CLUSTER_LIGHTS`] (40 × 25).
const CLUSTER_COLS: u32 = 40;
/// Light-grid spacing in metres.
const CLUSTER_SPACING: f32 = 2.0;
/// Light height above the ground plane.
const CLUSTER_LIGHT_Y: f32 = 1.2;
/// Cutoff radius: overlaps its neighbours so every cluster sees sources.
const CLUSTER_LIGHT_RANGE: f32 = 3.5;
/// Radiometric intensity of the bench sources.
const CLUSTER_LIGHT_INTENSITY: f32 = 4.0;
/// Warm colour of the bench sources.
const CLUSTER_LIGHT_COLOR: [f32; 3] = [1.0, 0.5, 0.2];
/// Ground extent of the cluster bench.
const CLUSTER_GROUND: f32 = 120.0;
/// Camera eye of the cluster bench: above and behind the light grid.
const CLUSTER_EYE: Vec3 = Vec3::new(0.0, 35.0, 45.0);
/// Far plane covering the whole grid.
const CLUSTER_FAR: f32 = 200.0;

/// The 1000 point sources of the cluster bench, on a centred ground grid.
// qual:allow(test_quality, untested) reason: "bench scaffolding; criterion measures it, there is no unit-test harness for a GPU bench scene"
fn cluster_lights() -> Vec<ornis_assets::scene::LightDesc> {
    let rows = CLUSTER_LIGHTS / CLUSTER_COLS;
    (0..CLUSTER_LIGHTS)
        .map(|i| {
            let col = i % CLUSTER_COLS;
            let row = i / CLUSTER_COLS;
            ornis_assets::scene::LightDesc::Point {
                position: Vec3::new(
                    (col as f32 - (CLUSTER_COLS - 1) as f32 / 2.0) * CLUSTER_SPACING,
                    CLUSTER_LIGHT_Y,
                    (row as f32 - (rows - 1) as f32 / 2.0) * CLUSTER_SPACING,
                ),
                intensity: CLUSTER_LIGHT_INTENSITY,
                color: CLUSTER_LIGHT_COLOR,
                range: ornis_core::units::Meters::new(CLUSTER_LIGHT_RANGE),
                shadow: ShadowCast::Disabled,
            }
        })
        .collect()
}

/// Offscreen surface config every bench renderer is built against.
// qual:allow(test_quality, untested) reason: "bench scaffolding; criterion measures it, there is no unit-test harness for a GPU bench scene"
fn bench_surface_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8Unorm,
        width: SIZE,
        height: SIZE,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

/// Renderer, ground mesh and colour target of the cluster bench, with the
/// 1000 sources uploaded and the camera set.
// qual:allow(test_quality, untested) reason: "bench scaffolding; criterion measures it, there is no unit-test harness for a GPU bench scene"
fn cluster_bench_setup(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> (Renderer3D, ornis_render::Mesh, wgpu::TextureView) {
    let renderer = Renderer3D::new(device, &bench_surface_config(), 1);
    renderer.set_clustered_lights(true);
    let mesh = ornis_render::create_plane(device, [CLUSTER_GROUND, CLUSTER_GROUND]);
    let material = {
        let mut mat = OpenPBRMaterial::dielectric();
        mat.base.color_rgb(BASE_COLOR);
        mat.specular.roughness(DEFAULT_ROUGHNESS);
        mat
    };
    renderer.upload_materials(device, queue, &[material]);
    let instance = InstanceData {
        model_matrix: Mat4::IDENTITY,
        normal_matrix: Mat4::IDENTITY,
        material_index: MaterialIdx::from_raw(0),
    };
    renderer.upload_instances(device, queue, &[instance]);
    renderer.set_lights(queue, AMBIENT, &cluster_lights());
    let upload = renderer.light_upload_stats();
    assert_eq!(
        upload.uploaded + upload.dropped_lights,
        CLUSTER_LIGHTS,
        "every source is either in the uniform window or reported dropped"
    );
    assert_eq!(
        upload.uploaded + renderer.cluster_light_stats().clustered,
        CLUSTER_LIGHTS,
        "the cluster storage takes every source beyond the uniform window"
    );
    let view = glam::camera::rh::view::look_at_mat4(CLUSTER_EYE, Vec3::ZERO, Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(FOV_DEG.to_radians(), 1.0, NEAR, CLUSTER_FAR);
    renderer.set_camera(
        queue,
        &(proj * view).to_cols_array_2d(),
        CLUSTER_EYE.to_array(),
    );
    (renderer, mesh, target_view(device))
}

/// Clustered frame with 1000 point sources, fully drained each iteration:
/// the number is the frame cost (assignment + shading + submit + wait), not
/// just the CPU recording side. 32 shadowed sources in the same scene wait
/// for the atlas debug view (#161); this scene casts no shadows.
fn bench_clustered_1000(c: &mut Criterion) {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!("SKIP: no wgpu adapter (run on any machine with lavapipe/GPU)");
        return;
    };
    let (renderer, mesh, target) = cluster_bench_setup(&device, &queue);
    let mut frame = RenderFrame3D::new_with(
        wgpu::TextureFormat::Rgba8Unorm,
        (SIZE, SIZE),
        Technique::Hybrid,
        Bloom::On,
    );
    let draw = |frame: &mut RenderFrame3D| {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("cluster frame"),
        });
        frame.render(
            RenderContext {
                device: &device,
                queue: &queue,
                encoder: &mut encoder,
                target: &target,
            },
            &renderer,
            &mesh,
            1,
        );
        queue.submit(std::iter::once(encoder.finish()));
        // Drain the frame so the number covers the GPU side too.
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
    };
    // Warm the plan's layout and texture pool before measuring.
    draw(&mut frame);
    let mut group = c.benchmark_group("clustered_1000");
    group.bench_function("frame", |b| b.iter(|| draw(&mut frame)));
    group.finish();
}

fn target_view(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("recording bench target"),
            size: wgpu::Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn bench_recording(c: &mut Criterion) {
    let Some((device, queue)) = ornis_render::try_headless_device() else {
        eprintln!("SKIP: no wgpu adapter (run on any machine with lavapipe/GPU)");
        return;
    };

    let renderer = Renderer3D::new(&device, &bench_surface_config(), 1);
    let mesh = ornis_render::create_sphere(&device, 1.0, SPHERE_LONGITUDES, SPHERE_LATITUDES);

    let material = {
        let mut mat = OpenPBRMaterial::dielectric();
        mat.base.color_rgb(BASE_COLOR);
        mat.specular.roughness(DEFAULT_ROUGHNESS);
        mat
    };
    renderer.upload_materials(&device, &queue, &[material]);
    let model = Mat4::from_translation(Vec3::ZERO);
    let instance = InstanceData {
        model_matrix: model,
        normal_matrix: model.inverse().transpose(),
        material_index: MaterialIdx::from_raw(0),
    };
    renderer.upload_instances(&device, &queue, &[instance]);
    renderer.set_lights(
        &queue,
        AMBIENT,
        &[ornis_assets::scene::LightDesc::Directional {
            direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::from_array(LIGHT_DIR))
                .expect("non-zero light direction"),
            intensity: 1.0,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Disabled,
        }],
    );
    let view =
        glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, 0.0, CAMERA_Z), Vec3::ZERO, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(FOV_DEG.to_radians(), 1.0, NEAR, FAR);
    let view_proj = proj * view;
    renderer.set_camera(&queue, &view_proj.to_cols_array_2d(), [0.0, 0.0, CAMERA_Z]);

    let view_seq = target_view(&device);
    let view_par = target_view(&device);
    let mut seq = RenderFrame3D::new_with(
        wgpu::TextureFormat::Rgba8Unorm,
        (SIZE, SIZE),
        Technique::Hybrid,
        Bloom::On,
    );
    let mut par = RenderFrame3D::new_with(
        wgpu::TextureFormat::Rgba8Unorm,
        (SIZE, SIZE),
        Technique::Hybrid,
        Bloom::On,
    );
    par.set_parallel_recording(true);

    // Warm both pools so texture allocation stays out of the measurement.
    let warm = |frame: &mut RenderFrame3D, target: &wgpu::TextureView| {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("warm"),
        });
        frame.render(
            RenderContext {
                device: &device,
                queue: &queue,
                encoder: &mut encoder,
                target,
            },
            &renderer,
            &mesh,
            1,
        );
        queue.submit(std::iter::once(encoder.finish()));
    };
    warm(&mut seq, &view_seq);
    warm(&mut par, &view_par);
    let _ = device.poll(wgpu::PollType::wait_indefinitely());

    let mut group = c.benchmark_group("recording");
    group.bench_function("sequential", |b| {
        b.iter(|| {
            let desc = wgpu::CommandEncoderDescriptor { label: None };
            let mut encoder = device.create_command_encoder(&desc);
            std::hint::black_box(&mut seq).render(
                RenderContext {
                    device: &device,
                    queue: &queue,
                    encoder: &mut encoder,
                    target: &view_seq,
                },
                &renderer,
                &mesh,
                1,
            );
            queue.submit(std::iter::once(encoder.finish()));
        })
    });
    group.bench_function("parallel", |b| {
        b.iter(|| {
            let desc = wgpu::CommandEncoderDescriptor { label: None };
            let mut encoder = device.create_command_encoder(&desc);
            std::hint::black_box(&mut par).render(
                RenderContext {
                    device: &device,
                    queue: &queue,
                    encoder: &mut encoder,
                    target: &view_par,
                },
                &renderer,
                &mesh,
                1,
            );
            queue.submit(std::iter::once(encoder.finish()));
        })
    });
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    group.finish();
}

criterion_group!(benches, bench_recording, bench_clustered_1000);
criterion_main!(benches);
