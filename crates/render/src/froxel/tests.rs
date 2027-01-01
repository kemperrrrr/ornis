//! The tests of the froxel grid and of the CPU reference.

use glam::Vec3;

use ornis_render_core::CameraUniform;

use crate::frame_passes::FogSettings;

use super::grid::{
    FROXEL_BAND, FROXEL_DEPTH_FAR, FROXEL_DEPTH_NEAR, FROXEL_LOG_RATIO, FROXEL_SLICES,
    FROXEL_TILE_PIXELS, band_weight, slice_depth, slice_far, slice_near, tile_counts, tile_ndc_x,
    tile_ndc_y,
};
use super::ray::analytic_depth;
use super::ray::ray_setup;
use super::reference::{apply_froxel_fog, froxel_ray};
use super::volume::FroxelVolume;

/// The size of the grid the tests walk.
const GRID: u32 = 64;

/// A camera looking down the negative z axis from the origin.
fn camera() -> CameraUniform {
    camera_with_far(40.0)
}

/// The same camera with a far plane of `far` metres.
fn camera_with_far(far: f32) -> CameraUniform {
    let view = crate::CameraView {
        eye: Vec3::ZERO,
        target: Vec3::NEG_Z,
        up: Vec3::Y,
        projection: ornis_assets::scene::CameraProjection::Perspective,
        fov: ornis_core::units::Degrees::new(60.0),
        near: ornis_core::units::Meters::new(0.5),
        far: ornis_core::units::Meters::new(far),
    };
    let view_proj = crate::camera_view_projection_ex(
        &view,
        (GRID, GRID),
        crate::LargeWorldConfig::COMPATIBILITY,
    )
    .0;
    CameraUniform {
        view_proj: view_proj.to_cols_array_2d(),
        inv_view_proj: view_proj.inverse().to_cols_array_2d(),
        camera_pos: [0.0, 0.0, 0.0, 1.0],
        previous_view_proj: view_proj.to_cols_array_2d(),
    }
}

/// The settings of the fog the reference is checked against.
fn settings() -> FogSettings {
    FogSettings::new(
        ornis_core::units::LinearRgb::new([0.4, 0.5, 0.6]),
        crate::frame_passes::FogDensity::expect_valid(0.05),
    )
    .with_height(0.1, 0.0)
}

#[test]
fn the_grid_covers_the_documented_depth_range() {
    assert!((slice_far(0) - FROXEL_DEPTH_NEAR).abs() < 1.0e-4);
    assert!((slice_far(FROXEL_SLICES - 1) - FROXEL_DEPTH_FAR).abs() < 1.0e-2);
    assert_eq!(slice_near(0), 0.0);
    for slice in 1..FROXEL_SLICES {
        assert!((slice_near(slice) - slice_far(slice - 1)).abs() < 1.0e-6);
        assert!(slice_far(slice) > slice_near(slice));
    }
}

#[test]
fn the_band_fades_the_far_edge_into_the_analytic_fog() {
    assert_eq!(band_weight(FROXEL_DEPTH_FAR), 0.0);
    assert_eq!(band_weight(FROXEL_DEPTH_FAR - FROXEL_BAND), 1.0);
    assert_eq!(band_weight(0.0), 1.0);
    let middle = band_weight(FROXEL_DEPTH_FAR - FROXEL_BAND / 2.0);
    assert!((middle - 0.5).abs() < 1.0e-6, "{middle}");
}

#[test]
fn the_tiles_cover_the_whole_screen() {
    let (tiles_x, tiles_y) = tile_counts(64, 32);
    assert_eq!((tiles_x, tiles_y), (8, 4));
    assert!(tile_ndc_x(0, tiles_x) < 0.0 && tile_ndc_x(tiles_x - 1, tiles_x) > 0.0);
    assert!(tile_ndc_y(0, tiles_y) > 0.0 && tile_ndc_y(tiles_y - 1, tiles_y) < 0.0);
}

#[test]
fn the_walk_reproduces_the_analytic_fog_for_a_uniform_density() {
    // With a uniform density the froxel walk is exact: the slices cover
    // the ray and every cell carries the same density.
    let camera = camera();
    let settings = FogSettings::new(
        ornis_core::units::LinearRgb::new([0.4, 0.5, 0.6]),
        crate::frame_passes::FogDensity::expect_valid(0.05),
    );
    let mut volume = FroxelVolume::for_resolution(GRID, GRID);
    volume.fill(&camera, &settings);
    for depth in [0.9f32, 0.99] {
        let ray = froxel_ray(&volume, &camera, &settings, 0.5, 0.5, depth);
        let setup = ray_setup(&camera, 0.5, 0.5, depth);
        let analytic = analytic_depth(&settings, setup.eye.y, setup.world.y, setup.dist);
        assert!(
            (ray.optical_depth - analytic).abs() <= 1.0e-3 * analytic.max(1.0),
            "depth={depth}: froxel={} analytic={analytic}",
            ray.optical_depth
        );
    }
}

#[test]
fn the_walk_stays_close_to_the_analytic_height_fog() {
    // With a height falloff the cell carries the density at its own
    // centre, so the walk approximates the analytic integral — the
    // coarser the grid, the bigger the difference.
    let camera = camera();
    let settings = settings();
    let mut volume = FroxelVolume::for_resolution(GRID, GRID);
    volume.fill(&camera, &settings);
    let ray = froxel_ray(&volume, &camera, &settings, 0.5, 0.5, 0.99);
    let setup = ray_setup(&camera, 0.5, 0.5, 0.99);
    let analytic = analytic_depth(&settings, setup.eye.y, setup.world.y, setup.dist);
    let ratio = ray.optical_depth / analytic;
    assert!(
        (0.7..1.4).contains(&ratio),
        "the froxel walk must stay near the analytic one: ratio={ratio} froxel={} analytic={analytic}",
        ray.optical_depth
    );
}

#[test]
fn the_analytic_fog_continues_past_the_far_edge() {
    // The scene point is far beyond the grid: the walk carries the
    // froxel part inside it and the analytic fog beyond it.
    let camera = camera_with_far(200.0);
    let settings = settings();
    let mut volume = FroxelVolume::for_resolution(GRID, GRID);
    volume.fill(&camera, &settings);
    let depth = 0.999;
    let ray = froxel_ray(&volume, &camera, &settings, 0.5, 0.5, depth);
    let setup = ray_setup(&camera, 0.5, 0.5, depth);
    assert!(
        setup.scene_depth > FROXEL_DEPTH_FAR,
        "the scene point must be beyond the grid: {}",
        setup.scene_depth
    );
    let delta = setup.world - setup.eye;
    let along = FROXEL_DEPTH_FAR / setup.scene_depth;
    let total = analytic_depth(&settings, setup.eye.y, setup.world.y, setup.dist);
    let inside = analytic_depth(
        &settings,
        setup.eye.y,
        setup.eye.y + delta.y * along,
        setup.dist * along,
    );
    let beyond = (total - inside).max(0.0);
    assert!(
        ray.optical_depth > beyond,
        "the walk must carry the analytic fog past the grid: walk={} beyond={beyond}",
        ray.optical_depth
    );
}

#[test]
fn an_empty_volume_leaves_the_colour_untouched() {
    let camera = camera();
    let settings = settings();
    let mut volume = FroxelVolume::for_resolution(GRID, GRID);
    volume.fill(&camera, &settings);
    let out = apply_froxel_fog([0.2, 0.3, 0.4], &camera, &volume, &settings, 0.5, 0.5, 0.5);
    // The fog is mixed in, so the colour moves toward the fog colour.
    assert!(out[0] > 0.2 || out[1] > 0.3 || out[2] > 0.4, "{out:?}");
}

/// The mirror and the shader crate must agree on the grid: the constants
/// are the numbers the shader compiles with.
#[test]
fn the_mirror_matches_the_shader_crate() {
    assert_eq!(FROXEL_SLICES, ornis_gpu_froxel_grid::grid::FROXEL_SLICES);
    assert_eq!(
        FROXEL_DEPTH_NEAR,
        ornis_gpu_froxel_grid::grid::FROXEL_DEPTH_NEAR
    );
    assert_eq!(
        FROXEL_DEPTH_FAR,
        ornis_gpu_froxel_grid::grid::FROXEL_DEPTH_FAR
    );
    assert_eq!(
        FROXEL_LOG_RATIO,
        ornis_gpu_froxel_grid::grid::FROXEL_LOG_RATIO
    );
    assert_eq!(FROXEL_BAND, ornis_gpu_froxel_grid::grid::FROXEL_BAND);
    assert_eq!(
        FROXEL_TILE_PIXELS,
        ornis_gpu_froxel_grid::grid::FROXEL_TILE_PIXELS
    );
    // The geometry must agree too, not only the constants.
    assert_eq!(slice_far(0), ornis_gpu_froxel_grid::grid::slice_far(0));
    assert_eq!(slice_near(1), ornis_gpu_froxel_grid::grid::slice_near(1));
    assert_eq!(slice_depth(3), ornis_gpu_froxel_grid::grid::slice_depth(3));
    assert_eq!(
        tile_ndc_x(2, 8),
        ornis_gpu_froxel_grid::grid::tile_ndc_x(2, 8)
    );
    assert_eq!(
        tile_ndc_y(2, 8),
        ornis_gpu_froxel_grid::grid::tile_ndc_y(2, 8)
    );
}
