//! CPU tests of the camera list's mesh LOD split (#126): the order and
//! per-level counts of the list, the hysteresis state it keeps per slot,
//! and the cases that leave the list whole.

use super::*;
use crate::lod::LodSelection;

mod gpu;

/// Boundaries of the test selection: with the 60° projection scale `√3`
/// they sit at eye distances of about 17.3, 43.3, and 115.5 radii.
const SIZES: [f32; 3] = [0.1, 0.04, 0.015];
/// Eye distance of each slot's unit sphere, out of level order on purpose.
const DISTANCES: [f32; 6] = [5.0, 30.0, 80.0, 200.0, 10.0, 60.0];

/// 60° view from the origin down `-z`, far enough for every test sphere.
fn camera() -> Mat4 {
    let view = glam::camera::rh::view::look_at_mat4(Vec3::ZERO, -Vec3::Z, Vec3::Y);
    let projection =
        glam::camera::rh::proj::directx::perspective(60.0_f32.to_radians(), 1.0, 0.1, 1000.0);
    projection * view
}

/// A unit sphere `distance` units down `-z`.
fn ahead(distance: f32) -> PerObjectGpu {
    instance_record(Mat4::from_translation(-Vec3::Z * distance))
}

/// A linear culler over the [`DISTANCES`] spheres with the test selection
/// for a mesh of `mesh_levels` levels.
fn lod_culler(mesh_levels: usize) -> (FrameCull, Vec<PerObjectGpu>) {
    let records: Vec<PerObjectGpu> = DISTANCES.iter().map(|&distance| ahead(distance)).collect();
    let mut cull = culler(FrameCulling::Linear, &records);
    cull.lod.selection = LodSelection {
        screen_sizes: SIZES,
        hysteresis: 0.1,
    };
    cull.lod.mesh_levels = mesh_levels;
    (cull, records)
}

/// The camera list of `cull` over every slot.
fn camera_list(cull: &mut FrameCull) -> Vec<u32> {
    let mut out = Vec::new();
    cull.list_view((&camera(), true), DISTANCES.len() as u32, &mut out);
    out
}

#[test]
fn the_camera_list_is_ordered_by_level() {
    let (mut cull, _) = lod_culler(4);
    let list = camera_list(&mut cull);
    assert_eq!(list, [0, 4, 1, 2, 5, 3], "ascending slots within a level");
    assert_eq!(cull.lod.counts, Some([2, 1, 2, 1]));
    assert_eq!(cull.stats.lod_listed, [2, 1, 2, 1]);
    assert_eq!(cull.stats.camera.listed, DISTANCES.len());
}

#[test]
fn the_mesh_caps_the_level() {
    let (mut cull, _) = lod_culler(2);
    let list = camera_list(&mut cull);
    assert_eq!(list, [0, 4, 1, 2, 3, 5]);
    assert_eq!(cull.lod.counts, Some([2, 4, 0, 0]));
}

#[test]
fn a_level_holds_inside_the_hysteresis_band() {
    let (mut cull, mut records) = lod_culler(4);
    let _ = camera_list(&mut cull);
    // Slot 1 drew level 1 at 30; at 18.2 it is inside the band of the
    // first boundary (15.6..19.1) and keeps level 1, while slot 4 comes
    // from level 0 to the same distance and keeps level 0.
    records[1] = ahead(18.2);
    records[4] = ahead(18.2);
    cull.sync_records(&records, Some(&[1, 4]));
    let list = camera_list(&mut cull);
    assert_eq!(cull.lod.counts, Some([2, 1, 2, 1]));
    assert_eq!(list, [0, 4, 1, 2, 5, 3]);
    records[1] = ahead(14.0);
    cull.sync_records(&records, Some(&[1]));
    let _ = camera_list(&mut cull);
    assert_eq!(cull.lod.counts, Some([3, 0, 2, 1]), "past the band");
}

#[test]
fn shadow_views_one_level_meshes_and_no_selection_keep_the_list() {
    let (mut cull, records) = lod_culler(4);
    let mut out = Vec::new();
    cull.list_view((&camera(), false), records.len() as u32, &mut out);
    assert_eq!(out, [0, 1, 2, 3, 4, 5], "shadow view");
    assert_eq!(cull.lod.counts, None);
    let (mut cull, _) = lod_culler(1);
    assert_eq!(camera_list(&mut cull), [0, 1, 2, 3, 4, 5], "one level");
    assert_eq!(cull.lod.counts, None);
    let (mut cull, _) = lod_culler(4);
    cull.lod.selection = LodSelection::OFF;
    assert_eq!(camera_list(&mut cull), [0, 1, 2, 3, 4, 5], "selection off");
    assert_eq!(cull.stats.lod_listed, [0; 4]);
}
