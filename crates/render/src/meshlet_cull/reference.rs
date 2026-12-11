//! CPU reference of the `ornis-gpu-meshlet-cull` kernel (#235, stage 2):
//! the same tests with the same slack and rounding bounds, summed in the
//! same order. The device gate checks the kernel's kept pairs and index
//! blocks against it.

use glam::{Mat4, Vec3};
use ornis_assets::meshlets::{Meshlet, MeshletSet};

use super::{MESHLET_BLOCK_INDICES, MESHLET_SLOT_VERTICES, MeshletView};
use crate::gpu_culling::cull_params;

/// Growth of a world sphere's radius (`SPHERE_SLACK` of the kernel).
pub(super) const SPHERE_SLACK: f32 = 1.0 / 256.0;
/// Rounding bound per unit of the terms' magnitudes (`ROUNDING`).
pub(super) const ROUNDING: f32 = 1.0 / 1_048_576.0;
/// Margin of the cone test (`CONE_SLACK`).
pub(super) const CONE_SLACK: f32 = 1.0 / 128.0;

/// A kept pair: the instance's `PerObject` index and the meshlet's index
/// in its [`MeshletSet`] (one slot record of the kernel's output).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeshletPair {
    /// The instance's `PerObject` record.
    pub object: u32,
    /// The meshlet.
    pub meshlet: u32,
}

/// The world sphere of `meshlet` under `model`: centre, then the reach
/// past which it lies wholly beyond a plane (`world_sphere` of the
/// kernel).
fn world_sphere(model: &Mat4, meshlet: &Meshlet) -> (Vec3, f32) {
    let [cx, cy, cz] = meshlet.center;
    let row = |axis: usize| {
        let (a, b, c) = (
            model.x_axis[axis] * cx,
            model.y_axis[axis] * cy,
            model.z_axis[axis] * cz,
        );
        let w = model.w_axis[axis];
        (a + b + c + w, a.abs() + b.abs() + c.abs() + w.abs())
    };
    let ((x, size_x), (y, size_y), (z, size_z)) = (row(0), row(1), row(2));
    let scale = model
        .x_axis
        .truncate()
        .length_squared()
        .max(model.y_axis.truncate().length_squared())
        .max(model.z_axis.truncate().length_squared());
    let radius = meshlet.radius * scale.sqrt();
    let reach = radius + radius * SPHERE_SLACK + ROUNDING * (size_x + size_y + size_z);
    (Vec3::new(x, y, z), reach)
}

/// How far `eye` sees past the meshlet's normal cone under `model`;
/// never positive for a mirrored or singular model (`cone_margin` of the
/// kernel).
fn cone_margin(model: &Mat4, meshlet: &Meshlet, eye: Vec3) -> f32 {
    let (x, y, z) = (
        model.x_axis.truncate(),
        model.y_axis.truncate(),
        model.z_axis.truncate(),
    );
    let from = eye - model.w_axis.truncate();
    let rows = [y.cross(z), z.cross(x), x.cross(y)];
    // glam by full path: the project's own `Vec3` shares these names.
    let determinant = glam::Vec3::dot(x, rows[0]);
    if determinant.is_nan() || determinant <= 0.0 {
        return f32::MIN;
    }
    let scale = 1.0 / determinant.max(f32::MIN_POSITIVE);
    let local = glam::Vec3::from(rows.map(|row| glam::Vec3::dot(row, from) * scale));
    let to_centre = glam::Vec3::from(meshlet.center) - local;
    let distance = glam::Vec3::length(to_centre);
    let along = glam::Vec3::dot(to_centre, glam::Vec3::from(meshlet.cone_axis));
    let needed = meshlet.cone_cutoff * distance + meshlet.radius;
    along - needed - CONE_SLACK * (distance + meshlet.radius)
}

/// Whether the kernel keeps a meshlet whose world sphere is
/// `(centre, reach)` and whose cone margin is `margin`: no plane of
/// `planes` has the sphere wholly beyond it (`outside_frustum` of the
/// kernel), and the cone test, when `backface` runs it, does not drop it.
fn survives(
    planes: &[[f32; 4]],
    (centre, reach): (Vec3, f32),
    margin: f32,
    backface: bool,
) -> bool {
    let outside = planes.iter().any(|&[nx, ny, nz, w]| {
        let distance = nx * centre.x + ny * centre.y + nz * centre.z + w;
        distance + reach + ROUNDING * w.abs() < 0.0
    });
    !outside && !(backface && margin > 0.0)
}

/// The pairs the kernel keeps, sorted: per level `L` of `set`, each
/// instance `listed[L]` names (by `PerObject` index, placed by
/// `models[index]`) against each meshlet of the level; levels past the
/// listed ones are not drawn.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
#[doc(hidden)]
#[must_use]
pub fn meshlet_cull_reference(
    set: &MeshletSet,
    models: &[Mat4],
    listed: &[Vec<u32>],
    view: &MeshletView,
) -> Vec<MeshletPair> {
    let planes = cull_params(&view.view_proj, 0).planes;
    let mut kept: Vec<MeshletPair> = set
        .levels
        .iter()
        .zip(listed)
        .flat_map(|(meshlets, objects)| {
            objects.iter().flat_map(move |&object| {
                meshlets
                    .clone()
                    .map(move |meshlet| MeshletPair { object, meshlet })
            })
        })
        .filter(|pair| {
            let (model, meshlet) = (
                &models[pair.object as usize],
                &set.meshlets[pair.meshlet as usize],
            );
            let margin = cone_margin(model, meshlet, view.eye);
            survives(&planes, world_sphere(model, meshlet), margin, view.backface)
        })
        .collect();
    kept.sort_unstable();
    kept
}

/// The index block the kernel writes for `meshlet` of `set` in output
/// slot `slot`: `slot · 64 + local` per corner, the triangles past the
/// meshlet's count degenerate on its first vertex.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
#[doc(hidden)]
#[must_use]
pub fn meshlet_block(set: &MeshletSet, meshlet: u32, slot: u32) -> Vec<u32> {
    let meshlet = &set.meshlets[meshlet as usize];
    let first = meshlet.triangle_offset as usize;
    let first_vertex = slot * MESHLET_SLOT_VERTICES;
    let mut block: Vec<u32> = set.triangles[first..first + meshlet.triangle_count as usize]
        .iter()
        .flatten()
        .map(|&local| first_vertex + u32::from(local))
        .collect();
    block.resize(MESHLET_BLOCK_INDICES as usize, first_vertex);
    block
}
