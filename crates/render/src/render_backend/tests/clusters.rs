//! Clustered-lighting GPU gates (#130): the flag plumbing, the
//! assignment-pass parity against the CPU reference, the 100+-light
//! golden scene and the ≤8-light bit-identity window. Skipped when no
//! adapter is available (CI without GPU/lavapipe).

use super::super::*;
use super::*;
use crate::renderer::cpu_assign_lights_to_clusters;
use crate::renderer::{CLUSTER_COUNT, ClusterBuffer, MAX_CLUSTERED_LIGHTS};
use crate::renderer::{
    CameraUniform, ClusterParams, ClusterSpan, ClusteredLights, GpuLight, InstanceData,
    LIGHT_KIND_DIRECTIONAL, LIGHT_KIND_DISK, LIGHT_KIND_POINT, LIGHT_KIND_RECTANGLE,
    LIGHT_KIND_SPOT, MaterialIdx, Renderer3D, ShadingDebug,
};
use ornis_assets::scene::ShadowCast;

/// Probe size: 320×180 keeps every gate under a second on lavapipe.
const PROBE_W: u32 = 320;
const PROBE_H: u32 = 180;
/// Light-grid columns/rows (16×8 = 128 point lights, 120 beyond the
/// uniform window).
const GRID_COLS: u32 = 16;
const GRID_ROWS: u32 = 8;
/// Light-grid spacing in meters (x and z).
const GRID_SPACING: f32 = 3.5;
/// Light height above the ground plane.
const LIGHT_Y: f32 = 1.2;
/// Light cutoff radius: covers the ground below, clears the cell
/// midpoints.
const LIGHT_RANGE: f32 = 2.4;
/// Light radiometric intensity.
const LIGHT_INTENSITY: f32 = 6.0;
/// Three-color cycle so every light has a dominant channel.
const LIGHT_COLORS: [[f32; 3]; 3] = [[1.0, 0.1, 0.1], [0.1, 1.0, 0.1], [0.1, 0.1, 1.0]];
/// Channel-dominance margin (post-tonemap sRGB bytes) for the
/// under-light pixel check.
const DOMINANCE_MARGIN: i32 = 40;
/// Brightness floor for the under-light pixel check.
const BRIGHT_FLOOR: u8 = 110;
/// Ceiling for a cell-midpoint pixel (ambient only — no light reaches).
const DARK_CEILING: u8 = 90;
/// Camera frame of the golden scene: high and far enough that every
/// light's ground point stays inside the frame (the window check needs
/// the ground pixel, not the clamped frame edge).
const EYE: glam::Vec3 = glam::Vec3::new(0.0, 30.0, 26.0);
/// Camera field of view.
const FOV: f32 = 60.0;
/// Camera near plane.
const NEAR: f32 = 0.5;
/// Camera far plane.
const FAR: f32 = 200.0;
/// Half of the NDC ↔ UV mapping.
const NDC_HALF: f32 = 0.5;
/// Search radius (pixels) around a projected point.
const SAMPLE_RADIUS: i32 = 2;
/// Camera eye of the assignment-parity scene.
const PARITY_EYE: glam::Vec3 = glam::Vec3::new(0.0, 2.5, 9.0);
/// Records of the parity scene that sit in the uniform window.
pub(super) const HEAD_COUNT: u32 = 2;

/// The 128-light grid: colored point lights over the origin plane.
fn light_grid() -> Vec<LightDesc> {
    let mut lights = Vec::new();
    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let x = grid_axis(col, GRID_COLS);
            let z = grid_axis(row, GRID_ROWS);
            let index = (row * GRID_COLS + col) % LIGHT_COLORS.len() as u32;
            lights.push(LightDesc::Point {
                position: glam::Vec3::new(x, LIGHT_Y, z),
                intensity: LIGHT_INTENSITY,
                color: LIGHT_COLORS[index as usize],
                range: ornis_core::units::Meters::new(LIGHT_RANGE),
                shadow: ShadowCast::Disabled,
            });
        }
    }
    lights
}

/// World coordinate of grid slot `i` of `count` (centered, `spacing`
/// apart).
fn grid_axis(i: u32, count: u32) -> f32 {
    (i as f32 - (count - 1) as f32 * NDC_HALF) * GRID_SPACING
}

/// Camera matrices of the golden scene (view, projection, eye).
fn scene_camera() -> (glam::Mat4, glam::Mat4, [f32; 3]) {
    let view = glam::camera::rh::view::look_at_mat4(EYE, glam::Vec3::ZERO, glam::Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(
        FOV.to_radians(),
        PROBE_W as f32 / PROBE_H as f32,
        NEAR,
        FAR,
    );
    (view, proj, EYE.to_array())
}

/// World position → probe pixel.
fn project_pixel(view_proj: &glam::Mat4, p: glam::Vec3) -> (i32, i32) {
    let clip = *view_proj * p.extend(1.0);
    let ndc = clip.truncate() / clip.w;
    let x = (ndc.x * NDC_HALF + NDC_HALF) * PROBE_W as f32;
    let y = (NDC_HALF - ndc.y * NDC_HALF) * PROBE_H as f32;
    (x as i32, y as i32)
}

/// Offscreen config matching the probe target.
fn probe_config() -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        width: PROBE_W,
        height: PROBE_H,
        present_mode: wgpu::PresentMode::AutoNoVsync,
        alpha_mode: wgpu::CompositeAlphaMode::Auto,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

/// Which frame API the probe records through.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FramePath {
    /// The legacy all-in-one [`Renderer3D::render_scene`].
    Legacy,
    /// The plan API (`RenderFrame3D::render_schedule_with_custom`).
    Plan,
}

/// Render the plane scene with `lights` through `renderer` on `path`
/// and read the RGBA8 pixels back.
fn render_scene_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    lights: &[LightDesc],
    path: FramePath,
) -> Vec<u8> {
    let (target, target_view, _) =
        probe::probe_color_target(device, "cluster probe", PROBE_W, PROBE_H);
    let mesh = crate::mesh::create_plane(device, [120.0, 120.0]);
    let material = {
        let mut m = ornis_core::OpenPBRMaterial::dielectric();
        m.base.color_rgb([0.8, 0.8, 0.8]);
        m.specular.roughness(0.8);
        m
    };
    renderer.upload_materials(device, queue, &[material]);
    renderer.upload_instances(
        device,
        queue,
        &[InstanceData {
            model_matrix: glam::Mat4::IDENTITY,
            normal_matrix: glam::Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(0),
        }],
    );
    renderer.set_lights(queue, [0.02, 0.02, 0.03], lights);
    let (view, proj, eye) = scene_camera();
    let view_proj = (proj * view).to_cols_array_2d();
    renderer.set_camera(queue, &view_proj, eye);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("cluster probe encoder"),
    });
    match path {
        FramePath::Legacy => {
            renderer.render_scene(device, queue, &mut encoder, &target_view, &mesh, 1);
        }
        FramePath::Plan => {
            let mut plan = crate::frame_exec::RenderFrame3D::new_with(
                wgpu::TextureFormat::Rgba8UnormSrgb,
                (PROBE_W, PROBE_H),
                crate::Technique::Hybrid,
                crate::Bloom::Off,
            );
            plan.render_schedule_with_custom(
                RenderContext {
                    device,
                    queue,
                    encoder: &mut encoder,
                    target: &target_view,
                },
                renderer,
                &mesh,
                1,
                &[],
            )
            .expect("the standard plan projects");
        }
    }
    probe::read_color_target(device, queue, encoder, &target, (PROBE_W, PROBE_H))
}

/// Brightest pixel of the window around (`px`, `py`) as RGB.
fn dominant_in_window(pixels: &[u8], px: i32, py: i32) -> (u8, u8, u8) {
    let mut best = (0u8, 0u8, 0u8);
    let mut best_sum = 0u16;
    for dy in -SAMPLE_RADIUS..=SAMPLE_RADIUS {
        for dx in -SAMPLE_RADIUS..=SAMPLE_RADIUS {
            let x = (px + dx).clamp(0, PROBE_W as i32 - 1) as usize;
            let y = (py + dy).clamp(0, PROBE_H as i32 - 1) as usize;
            let offset = (y * PROBE_W as usize + x) * 4;
            let candidate = (pixels[offset], pixels[offset + 1], pixels[offset + 2]);
            let sum = candidate.0 as u16 + candidate.1 as u16 + candidate.2 as u16;
            if sum > best_sum {
                best_sum = sum;
                best = candidate;
            }
        }
    }
    best
}

/// The exact probe pixel at (`px`, `py`), clamped into the frame.
fn pixel_at(pixels: &[u8], px: i32, py: i32) -> (u8, u8, u8) {
    let x = px.clamp(0, PROBE_W as i32 - 1) as usize;
    let y = py.clamp(0, PROBE_H as i32 - 1) as usize;
    let offset = (y * PROBE_W as usize + x) * 4;
    (pixels[offset], pixels[offset + 1], pixels[offset + 2])
}

/// The flag is on by default (#234) and round-trips through the setter.
#[test]
fn clustered_flag_roundtrips() {
    assert!(RenderBackendConfig::default().clustered_lights);
    let Some((device, _queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping clustered flag roundtrip");
        return;
    };
    let renderer = Renderer3D::new(&device, &probe_config(), 1);
    assert!(renderer.clustered_lights_enabled());
    renderer.set_clustered_lights(false);
    assert!(!renderer.clustered_lights_enabled());
    renderer.set_clustered_lights(true);
    assert!(renderer.clustered_lights_enabled());
}

/// Records of the assignment-parity scene: two head directionals (kind only
/// — the assignment never reads their color), twelve ranged points along x,
/// one far offscreen point, one downward spot, and two area records (a
/// rectangle with `kind.yzw` = v axis, `params.yz` = half extents; a disk
/// with `kind.yzw` = normal, `params.y` = radius) whose bounds are the range
/// sphere grown by the described emitter sphere.
fn parity_records() -> Vec<GpuLight> {
    let mut records = Vec::new();
    for _ in 0..2u32 {
        records.push(gpu_record(
            LIGHT_KIND_DIRECTIONAL,
            [0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, -1.0],
        ));
    }
    for i in 0..12u32 {
        records.push(gpu_record(
            LIGHT_KIND_POINT,
            [i as f32 * 0.3, 0.5, 0.0, 1.0],
            [0.0, 0.0, 1.0, 0.0],
            [1.5, 0.0, 0.0, -1.0],
        ));
    }
    records.push(gpu_record(
        LIGHT_KIND_POINT,
        [500.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 0.0],
        [2.0, 0.0, 0.0, -1.0],
    ));
    records.push(gpu_record(
        LIGHT_KIND_SPOT,
        [0.0, 5.0, 0.0, 1.0],
        [0.0, -1.0, 0.0, 0.0],
        [6.0, 0.9, 0.8, -1.0],
    ));
    let mut area = gpu_record(
        LIGHT_KIND_RECTANGLE,
        [0.3, 0.6, 1.0, 1.0],
        [1.0, 0.0, 0.0, 0.0],
        [3.0, 1.0, 0.5, -1.0],
    );
    area.kind = [LIGHT_KIND_RECTANGLE, 0.0, 0.0, 1.0];
    records.push(area);
    let mut disk = gpu_record(
        LIGHT_KIND_DISK,
        [-0.4, 0.4, 1.0, 1.0],
        [0.0, 0.0, 1.0, 0.0],
        [3.0, 0.7, 0.0, -1.0],
    );
    disk.kind = [LIGHT_KIND_DISK, 0.0, 1.0, 0.0];
    records.push(disk);
    records
}

/// Cluster rig, parity records and view-projection of the assignment
/// gates.
pub(super) fn assignment_rig(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
) -> (ClusteredLights, Vec<GpuLight>, glam::Mat4) {
    let view = glam::camera::rh::view::look_at_mat4(PARITY_EYE, glam::Vec3::ZERO, glam::Vec3::Y);
    let proj =
        glam::camera::rh::proj::directx::perspective(FOV.to_radians(), 16.0 / 9.0, 0.1, 100.0);
    let view_proj = proj * view;
    let records = parity_records();
    let camera = CameraUniform {
        view_proj: view_proj.to_cols_array_2d(),
        inv_view_proj: glam::Mat4::IDENTITY.to_cols_array_2d(),
        camera_pos: [PARITY_EYE.x, PARITY_EYE.y, PARITY_EYE.z, 1.0],
        previous_view_proj: view_proj.to_cols_array_2d(),
    };
    let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("cluster test camera"),
        size: std::mem::size_of::<CameraUniform>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&camera_buffer, 0, bytemuck::bytes_of(&camera));
    let clusters = ClusteredLights::new(device, &camera_buffer);
    (clusters, records, view_proj)
}

/// The assignment compute pass reproduces the CPU reference: same
/// per-cluster counts and index lists, no overflow, cursor equal to
/// the total.
#[test]
fn gpu_assignment_matches_cpu_reference() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping cluster assignment parity");
        return;
    };
    let (clusters, records, view_proj) = assignment_rig(&device, &queue);
    let params = ClusterParams {
        light_count: records.len() as u32,
        head_count: HEAD_COUNT,
        clustered: 1,
        _pad: 0,
    };
    clusters.write_frame(
        &queue,
        &params,
        &records[..HEAD_COUNT as usize],
        &records[HEAD_COUNT as usize..],
    );
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("cluster test encoder"),
    });
    clusters.dispatch(&mut encoder);
    queue.submit(std::iter::once(encoder.finish()));

    let reference = cpu_assign_lights_to_clusters(&records, HEAD_COUNT, &view_proj);
    let grid_bytes = clusters
        .read_back(
            &device,
            &queue,
            ClusterBuffer::Grid,
            CLUSTER_COUNT as u64 * std::mem::size_of::<ClusterSpan>() as u64,
        )
        .expect("grid readback");
    let grid: Vec<ClusterSpan> = grid_bytes
        .chunks_exact(std::mem::size_of::<ClusterSpan>())
        .map(bytemuck::pod_read_unaligned)
        .collect();
    let counter_bytes = clusters
        .read_back(&device, &queue, ClusterBuffer::Counters, 8)
        .expect("counters");
    let counters: [u32; 2] = bytemuck::pod_read_unaligned(&counter_bytes[..8]);
    let total: u32 = reference.lists.iter().map(|list| list.len() as u32).sum();
    assert_eq!(counters[0], total, "cursor must claim the reference total");
    assert_eq!(counters[1], reference.overflow, "no overflow expected");
    let list_bytes = clusters
        .read_back(
            &device,
            &queue,
            ClusterBuffer::Indices,
            total as u64 * std::mem::size_of::<u32>() as u64,
        )
        .expect("index-list readback");
    let list: Vec<u32> = list_bytes
        .chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().expect("u32 word")))
        .collect();
    for (cluster, span) in grid.iter().enumerate() {
        let want = &reference.lists[cluster];
        assert_eq!(span.count as usize, want.len(), "cluster {cluster} count");
        let got = &list[span.offset as usize..span.offset as usize + span.count as usize];
        assert_eq!(got, &want[..], "cluster {cluster} list");
    }
}

/// Lights in the uniform window of the heat probe: they never enter a
/// cluster span, whatever their position.
const HEAT_HEAD: u32 = 8;
/// Ground-plane groups beyond the head, in upload order: (lights, world x).
/// Each group's span is its size, so the ramp shows red (8), green-yellow
/// (4) and blue (0, sampled off every group).
const HEAT_GROUPS: [(u32, f32); 2] = [(8, -10.0), (4, 0.0)];
/// Range of every heat-probe light: reaches the ground pixel a couple of
/// metres behind its projection, not the group ten metres away.
const HEAT_RANGE: f32 = 3.5;
/// Channel margin for the hue checks (post-tonemap sRGB bytes).
const HEAT_MARGIN: i32 = 24;

/// Range of the window fillers: they shade nothing, they only fill slots.
const HEAT_FILLER_RANGE: f32 = 0.01;

/// [`HEAT_HEAD`] window fillers: they never enter a cluster span.
fn heat_head_lights() -> impl Iterator<Item = LightDesc> {
    (0..HEAT_HEAD).map(|_| LightDesc::Point {
        position: glam::Vec3::new(0.0, LIGHT_Y, 0.0),
        intensity: 0.0,
        color: [1.0, 1.0, 1.0],
        range: ornis_core::units::Meters::new(HEAT_FILLER_RANGE),
        shadow: ShadowCast::Disabled,
    })
}

/// The heat-probe lights: the window fillers, then [`HEAT_GROUPS`]
/// coincident sources.
fn heat_lights() -> Vec<LightDesc> {
    let mut lights: Vec<LightDesc> = heat_head_lights().collect();
    for (count, x) in HEAT_GROUPS {
        for _ in 0..count {
            lights.push(LightDesc::Point {
                position: glam::Vec3::new(x, LIGHT_Y, 0.0),
                intensity: LIGHT_INTENSITY,
                color: [1.0, 1.0, 1.0],
                range: ornis_core::units::Meters::new(HEAT_RANGE),
                shadow: ShadowCast::Disabled,
            });
        }
    }
    lights
}

/// `ClusterHeat` tints a pixel by its cluster's span on the fixed ramp:
/// a known number of sources per cluster gives the expected hue
/// (red at the saturation count, green-yellow halfway, blue for an empty
/// cluster), the beauty frame is untouched once the view is off, and each
/// frame reaps once.
#[test]
fn cluster_heat_paints_the_span_and_beauty_is_unchanged() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping cluster heat probe");
        return;
    };
    let renderer = Renderer3D::new(&device, &probe_config(), 1);
    renderer.set_clustered_lights(true);
    let lights = heat_lights();
    let beauty = render_scene_pixels(&device, &queue, &renderer, &lights, FramePath::Legacy);
    let polls = renderer.cluster_readback_polls();
    renderer.set_shading_debug(ShadingDebug::ClusterHeat);
    let heat = render_scene_pixels(&device, &queue, &renderer, &lights, FramePath::Legacy);
    assert_eq!(
        renderer.cluster_readback_polls() - polls,
        1,
        "one reap per frame"
    );
    let (view, proj, _) = scene_camera();
    let view_proj = proj * view;
    // Saturated group: span 8 is the red end of the ramp.
    let (px, py) = project_pixel(&view_proj, glam::Vec3::new(HEAT_GROUPS[0].1, LIGHT_Y, 0.0));
    let (r, g, b) = pixel_at(&heat, px, py);
    assert!(
        i32::from(r) > i32::from(g) + HEAT_MARGIN && i32::from(r) > i32::from(b) + HEAT_MARGIN,
        "span 8 must be red: {r}/{g}/{b}"
    );
    // Halfway group: span 4 is between green and yellow.
    let (px, py) = project_pixel(&view_proj, glam::Vec3::new(HEAT_GROUPS[1].1, LIGHT_Y, 0.0));
    let (r, g, b) = pixel_at(&heat, px, py);
    assert!(
        i32::from(g) > i32::from(r) + HEAT_MARGIN && i32::from(g) > i32::from(b) + HEAT_MARGIN,
        "span 4 must lean green: {r}/{g}/{b}"
    );
    // Empty cluster: nothing in the span, the blue end.
    let (px, py) = project_pixel(&view_proj, glam::Vec3::new(0.0, 0.0, -15.0));
    let (r, g, b) = pixel_at(&heat, px, py);
    assert!(
        i32::from(b) > i32::from(r) + HEAT_MARGIN && i32::from(b) > i32::from(g) + HEAT_MARGIN,
        "an empty cluster must be blue: {r}/{g}/{b}"
    );
    // The selector is only a view: beauty is byte-identical once it is off.
    renderer.set_shading_debug(ShadingDebug::Beauty);
    let beauty_again = render_scene_pixels(&device, &queue, &renderer, &lights, FramePath::Legacy);
    assert_eq!(beauty, beauty_again, "beauty must not depend on the view");
    // The plan path dispatches the assignment too, so it owes the same
    // single non-blocking reap per frame.
    let polls = renderer.cluster_readback_polls();
    let _ = render_scene_pixels(&device, &queue, &renderer, &lights, FramePath::Plan);
    assert_eq!(
        renderer.cluster_readback_polls() - polls,
        1,
        "the plan path reaps once per frame"
    );
}

/// 128 point lights over a plane: the uniform window keeps 8 and drops
/// 120, the cluster storage carries all 120 beyond it, and every light
/// tints the ground below with its own color — the gate that the
/// clustered path actually lights the frame (#130).
#[test]
fn hundred_point_lights_reach_the_frame() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping cluster golden scene");
        return;
    };
    let renderer = Renderer3D::new(&device, &probe_config(), 1);
    renderer.set_clustered_lights(true);
    let pixels = render_scene_pixels(&device, &queue, &renderer, &light_grid(), FramePath::Legacy);
    // Upload accounting: the window dropped 120 lights, the cluster
    // storage uploaded exactly those.
    assert_eq!(renderer.light_upload_stats().dropped_lights, 120);
    let stats = renderer.cluster_light_stats();
    assert_eq!(stats.clustered, 120);
    assert_eq!(stats.dropped, 0);
    assert!(stats.clustered < MAX_CLUSTERED_LIGHTS);

    let (view, proj, _) = scene_camera();
    let view_proj = proj * view;
    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let index = (row * GRID_COLS + col) % LIGHT_COLORS.len() as u32;
            let ground = glam::Vec3::new(grid_axis(col, GRID_COLS), 0.0, grid_axis(row, GRID_ROWS));
            let (px, py) = project_pixel(&view_proj, ground);
            let (r, g, b) = dominant_in_window(&pixels, px, py);
            let color = LIGHT_COLORS[index as usize];
            let (strong, weak_a, weak_b) = if color[0] > color[1].max(color[2]) {
                (r, g, b)
            } else if color[1] > color[2] {
                (g, r, b)
            } else {
                (b, r, g)
            };
            assert!(
                i32::from(strong) > i32::from(weak_a) + DOMINANCE_MARGIN
                    && i32::from(strong) > i32::from(weak_b) + DOMINANCE_MARGIN,
                "light ({col},{row}) must tint the ground: {strong} vs {weak_a}/{weak_b}"
            );
            assert!(
                strong > BRIGHT_FLOOR,
                "light ({col},{row}) must brighten the ground: {strong}"
            );
        }
    }
    // The grid center (0, 0, 0) is a cell-center point: 2.75 m from
    // each of the four nearest lights, so its exact pixel (including
    // the pixel's own footprint) stays beyond the 2.4 m range —
    // ambient only. Checked at the exact pixel: the brightest-in-window
    // probe would graze the hot spot of the (8,4) light two pixels
    // away (the cutoff only starts at 99% of the range).
    let mid = glam::Vec3::ZERO;
    let (mx, my) = project_pixel(&view_proj, mid);
    let (r, g, b) = pixel_at(&pixels, mx, my);
    assert!(
        r.max(g).max(b) < DARK_CEILING,
        "cell midpoint must stay dark: {r}/{g}/{b}"
    );
}

/// With ≤8 lights every light fits the uniform window, the cluster
/// span is zero, assignment is skipped, and the clustered-on frame is
/// byte-identical to the clustered-off frame (the same shader binary,
/// the same storage records — only data differs).
#[test]
fn clustered_window_is_bit_identical_below_eight_lights() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping cluster parity window");
        return;
    };
    let lights: Vec<LightDesc> = (0..6)
        .map(|i| LightDesc::Point {
            position: glam::Vec3::new(grid_axis(i, 6), LIGHT_Y, 0.0),
            intensity: LIGHT_INTENSITY,
            color: LIGHT_COLORS[i as usize % LIGHT_COLORS.len()],
            range: ornis_core::units::Meters::new(LIGHT_RANGE),
            shadow: ShadowCast::Disabled,
        })
        .collect();
    let config = probe_config();
    let off = Renderer3D::new(&device, &config, 1);
    off.set_clustered_lights(false);
    let on = Renderer3D::new(&device, &config, 1);
    assert!(on.clustered_lights_enabled());
    let pixels_off = render_scene_pixels(&device, &queue, &off, &lights, FramePath::Legacy);
    let pixels_on = render_scene_pixels(&device, &queue, &on, &lights, FramePath::Legacy);
    assert_eq!(
        off.light_upload_stats().dropped_lights,
        0,
        "the parity scene must fit the uniform window"
    );
    assert_eq!(on.cluster_light_stats().clustered, 0);
    assert_eq!(
        on.cluster_dispatch_count(),
        0,
        "≤8 lights must skip cs_main dispatch"
    );
    assert_eq!(
        on.cluster_readback_polls(),
        0,
        "≤8 lights must skip occupancy readback polling"
    );
    assert_eq!(pixels_off, pixels_on, "≤8 lights: bit-identical frames");
}

/// Frames with zero clustered lights (≤8 lights or directional-only >8)
/// skip the assignment dispatch and occupancy readback even after an
/// earlier clustered frame populated the grid, without leaking stale
/// spans or occupancy stats (#234).
#[test]
fn zero_clustered_lights_skip_dispatch_and_clear_stale_grid() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping zero-clustered-lights skip gate");
        return;
    };
    let config = probe_config();
    let renderer = Renderer3D::new(&device, &config, 1);
    let _ = render_scene_pixels(&device, &queue, &renderer, &light_grid(), FramePath::Legacy);
    let dispatches_after_grid = renderer.cluster_dispatch_count();
    let polls_after_grid = renderer.cluster_readback_polls();
    assert!(dispatches_after_grid > 0);
    assert_eq!(polls_after_grid, 1);
    assert_eq!(renderer.cluster_light_stats().clustered, 120);

    let few_points: Vec<LightDesc> = (0..4)
        .map(|i| LightDesc::Point {
            position: glam::Vec3::new(grid_axis(i, 4), LIGHT_Y, 0.0),
            intensity: LIGHT_INTENSITY,
            color: LIGHT_COLORS[i as usize % LIGHT_COLORS.len()],
            range: ornis_core::units::Meters::new(LIGHT_RANGE),
            shadow: ShadowCast::Disabled,
        })
        .collect();
    let pixels_after =
        render_scene_pixels(&device, &queue, &renderer, &few_points, FramePath::Legacy);
    assert_eq!(
        renderer.cluster_dispatch_count(),
        dispatches_after_grid,
        "dropping to ≤8 lights must skip cs_main dispatch"
    );
    assert_eq!(
        renderer.cluster_readback_polls(),
        polls_after_grid,
        "dropping to ≤8 lights must skip occupancy readback polling"
    );
    assert_eq!(
        renderer.cluster_light_stats(),
        crate::renderer::ClusterLightStats::default(),
        "stale occupancy must not leak after dropping to zero clustered lights"
    );

    let off = Renderer3D::new(&device, &config, 1);
    off.set_clustered_lights(false);
    let pixels_off = render_scene_pixels(&device, &queue, &off, &few_points, FramePath::Legacy);
    assert_eq!(
        pixels_after, pixels_off,
        "stale cluster grid must not leak into a ≤8-light frame"
    );

    let directionals: Vec<LightDesc> = (0..10)
        .map(|_| LightDesc::Directional {
            direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.3, -1.0, 0.2))
                .expect("direction"),
            intensity: 1.0,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Disabled,
        })
        .collect();
    let _ = render_scene_pixels(&device, &queue, &renderer, &directionals, FramePath::Legacy);
    assert_eq!(renderer.light_upload_stats().dropped_lights, 2);
    assert_eq!(renderer.cluster_light_stats().clustered, 0);
    assert_eq!(
        renderer.cluster_dispatch_count(),
        dispatches_after_grid,
        "directional-only overflow has zero clustered lights and must skip dispatch"
    );
}

/// One packed assignment-gate record from the raw fields (#130): color
/// is irrelevant to the assignment (never read), the shadow slot stays
/// zeroed.
pub(super) fn gpu_record(
    kind: f32,
    position: [f32; 4],
    direction: [f32; 4],
    params: [f32; 4],
) -> GpuLight {
    GpuLight {
        kind: [kind, 0.0, 0.0, 0.0],
        direction,
        position,
        color: [1.0, 1.0, 1.0, 1.0],
        params,
        shadow_vp: [[0.0; 4]; 4],
    }
}
