//! Zero-clustered-lights skip gates (#234): verify that frames with no
//! clustered lights skip `cs_main` dispatch and occupancy readback polling
//! across `128 → 4 → 10 directional → 128` transitions on both the legacy
//! and plan frame paths, without leaking stale grid spans or stats.

use super::clusters::{
    FramePath, LIGHT_COLORS, LIGHT_INTENSITY, LIGHT_RANGE, LIGHT_Y, grid_axis, light_grid,
    probe_config, render_scene_pixels,
};
use super::try_device;
use crate::renderer::{ClusterLightStats, Renderer3D};
use ornis_assets::scene::{LightDesc, ShadowCast};

/// Four point lights that fit inside the uniform window.
fn four_points() -> Vec<LightDesc> {
    (0..4)
        .map(|i| LightDesc::Point {
            position: glam::Vec3::new(grid_axis(i, 4), LIGHT_Y, 0.0),
            intensity: LIGHT_INTENSITY,
            color: LIGHT_COLORS[i as usize % LIGHT_COLORS.len()],
            range: ornis_core::units::Meters::new(LIGHT_RANGE),
            shadow: ShadowCast::Disabled,
        })
        .collect()
}

/// Ten directional lights: overflow stays in `dropped_lights`, zero enter
/// the cluster tail.
fn ten_directionals() -> Vec<LightDesc> {
    (0..10)
        .map(|_| LightDesc::Directional {
            direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.3, -1.0, 0.2))
                .expect("direction"),
            intensity: 1.0,
            color: [1.0, 1.0, 1.0],
            shadow: ShadowCast::Disabled,
        })
        .collect()
}

/// Runs the `128 → 4 → 10 directional → 128` transition on `path`.
fn verify_skip_and_return(device: &wgpu::Device, queue: &wgpu::Queue, path: FramePath) {
    let config = probe_config();
    let grid = light_grid();
    let few = four_points();
    let dirs = ten_directionals();

    let renderer = Renderer3D::new(device, &config, 1);
    let _ = render_scene_pixels(device, queue, &renderer, &grid, path);
    let dispatches_after_grid = renderer.cluster_dispatch_count();
    let polls_after_grid = renderer.cluster_readback_polls();
    assert!(dispatches_after_grid > 0);
    assert_eq!(polls_after_grid, 1);
    assert_eq!(renderer.cluster_light_stats().clustered, 120);

    // Drop to ≤8 point lights: skip dispatch/poll, zero stats, no stale span leak.
    let pixels_after = render_scene_pixels(device, queue, &renderer, &few, path);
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
        ClusterLightStats::default(),
        "stale occupancy must not leak after dropping to zero clustered lights"
    );
    let off = Renderer3D::new(device, &config, 1);
    off.set_clustered_lights(false);
    let pixels_off = render_scene_pixels(device, queue, &off, &few, path);
    assert_eq!(
        pixels_after, pixels_off,
        "stale cluster grid must not leak into a ≤8-light frame"
    );

    // Directional-only overflow (>8): zero clustered lights, still skip dispatch.
    let _ = render_scene_pixels(device, queue, &renderer, &dirs, path);
    assert_eq!(renderer.light_upload_stats().dropped_lights, 2);
    assert_eq!(renderer.cluster_light_stats().clustered, 0);
    assert_eq!(
        renderer.cluster_dispatch_count(),
        dispatches_after_grid,
        "directional-only overflow has zero clustered lights and must skip dispatch"
    );

    // Return to 128 point lights: dispatch resumes and pixels match a fresh renderer.
    let pixels_back = render_scene_pixels(device, queue, &renderer, &grid, path);
    assert!(
        renderer.cluster_dispatch_count() > dispatches_after_grid,
        "returning to 128 lights must resume cs_main dispatch"
    );
    assert_eq!(
        renderer.cluster_readback_polls(),
        polls_after_grid + 1,
        "returning to 128 lights must resume occupancy readback polling"
    );
    assert_eq!(renderer.cluster_light_stats().clustered, 120);
    let fresh = Renderer3D::new(device, &config, 1);
    let pixels_fresh = render_scene_pixels(device, queue, &fresh, &grid, path);
    assert_eq!(
        pixels_back, pixels_fresh,
        "returning to 128 lights must match a fresh clustered renderer"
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

/// Frames with zero clustered lights skip dispatch and readback across
/// transitions on both legacy and plan frame paths (#234).
#[test]
fn zero_clustered_lights_skip_dispatch_and_clear_stale_grid() {
    let Some((device, queue)) = try_device() else {
        eprintln!("no GPU adapter; skipping zero-clustered-lights skip gate");
        return;
    };
    verify_skip_and_return(&device, &queue, FramePath::Legacy);
    verify_skip_and_return(&device, &queue, FramePath::Plan);
}
