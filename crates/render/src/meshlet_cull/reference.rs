//! CPU reference of the `ornis-gpu-meshlet-cull` kernel (#235, stage 2):
//! the same tests with the same slack and rounding bounds, summed in the
//! same order. The device gate checks the kernel's kept pairs and index
//! blocks against it.

use glam::{Mat4, Vec3};
use ornis_assets::meshlets::{Meshlet, MeshletSet};

use super::{MeshletScreen, MeshletView};
use crate::gpu_culling::cull_params;

/// Growth of a world sphere's radius (`SPHERE_SLACK` of the kernel).
pub(super) const SPHERE_SLACK: f32 = 1.0 / 256.0;
/// Rounding bound per unit of the terms' magnitudes (`ROUNDING`).
pub(super) const ROUNDING: f32 = 1.0 / 1_048_576.0;
/// Margin of the cone test (`CONE_SLACK`).
pub(super) const CONE_SLACK: f32 = 1.0 / 128.0;
/// Snapping slack of the pixel test in pixels (`SNAP_SLACK`).
pub(super) const SNAP_SLACK: f32 = 0.0625;
/// Bound on a model row's `Σ |m|` per unit of its largest column length
/// (`ROW_REACH`).
const ROW_REACH: f32 = 3.0;
/// Lower bound of a clip `w` the pixel test projects past (`MIN_W`).
const MIN_W: f32 = 1.0e-6;
/// One half (`HALF`).
const HALF: f32 = 0.5;
/// Lanes of clip `x`, `y` and `w` in a view-projection column.
const SCREEN_LANES: [usize; 3] = [0, 1, 3];
/// Half-width of the band around a test's threshold, relative to the
/// magnitudes the test sums, inside which the kernel's float evaluation
/// may reach the other verdict ([`meshlet_cull_ties`]): `2⁻¹⁴`, 512
/// roundings of an `f32` term.
pub(super) const TIE_BAND: f32 = 1.0 / 16_384.0;

/// A kept pair: the instance's `PerObject` index and the meshlet's index
/// in its [`MeshletSet`] (one slot record of the kernel's output).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeshletPair {
    /// The instance's `PerObject` record.
    pub object: u32,
    /// The meshlet.
    pub meshlet: u32,
}

/// A world sphere: centre, the reach past which it lies wholly beyond a
/// plane, and the magnitude sums of the centre's terms.
#[derive(Clone, Copy)]
struct Sphere {
    /// Centre.
    centre: Vec3,
    /// Radius plus slack.
    reach: f32,
    /// Magnitude sums of the centre's `x`, `y` and `z` terms.
    size: [f32; 3],
}

/// The world sphere of `meshlet` under `model` (`world_sphere` of the
/// kernel).
fn world_sphere(model: &Mat4, meshlet: &Meshlet) -> Sphere {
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
    Sphere {
        centre: Vec3::new(x, y, z),
        reach,
        size: [size_x, size_y, size_z],
    }
}

/// Clip lane `row` of the sphere's centre, its spread over the sphere and
/// the magnitude sum of the vertex stage's terms (`clip_lane` of the
/// kernel).
fn clip_lane([r0, r1, r2, r3]: [f32; 4], sphere: Sphere) -> (f32, f32, f32) {
    let centre = sphere.centre;
    let value = r0 * centre.x + r1 * centre.y + r2 * centre.z + r3;
    let spread = sphere.reach * (r0 * r0 + r1 * r1 + r2 * r2).sqrt();
    let grown = ROW_REACH * sphere.reach;
    let [sx, sy, sz] = sphere.size;
    let terms =
        r0.abs() * (sx + grown) + r1.abs() * (sy + grown) + r2.abs() * (sz + grown) + r3.abs();
    (value, spread, terms)
}

/// The pixel span of a clip interval over the depths (`span` of the
/// kernel).
fn span((low, high): (f32, f32), (near, far): (f32, f32), half: f32) -> (f32, f32) {
    let first = if low < 0.0 { low / near } else { low / far };
    let last = if high > 0.0 { high / near } else { high / far };
    (first * half + half, last * half + half)
}

/// How many pixel centres the span misses by (`centre_gap` of the
/// kernel), its slack widened by `band` of its ends' and the half size's
/// magnitudes.
fn centre_gap((first, last): (f32, f32), half: f32, band: f32) -> f32 {
    let magnitude = first.abs() + last.abs();
    let slack = SNAP_SLACK + ROUNDING * magnitude + band * (magnitude + half);
    (first - slack - HALF).ceil() - (last + slack - HALF).floor()
}

/// The sphere's pixel gap on `screen` (`pixel_gap` of the kernel): positive
/// when its screen rectangle holds no pixel centre on one axis. A nonzero
/// `band` widens the slack and raises the depth bound by that share of
/// the magnitudes (toward keeping when positive).
fn pixel_gap(sphere: Sphere, screen: &MeshletScreen, band: f32) -> f32 {
    let [
        (x, spread_x, terms_x),
        (y, spread_y, terms_y),
        (w, spread_w, terms_w),
    ] = SCREEN_LANES
        .map(|lane| clip_lane(glam::Mat4::row(&screen.view_proj, lane).to_array(), sphere));
    let error = ROUNDING * (terms_x + terms_y + 2.0 * terms_w);
    let (reach_x, reach_y, reach_w) = (spread_x + error, spread_y + error, spread_w + error);
    let depths = (w - reach_w, w + reach_w);
    let (half_x, half_y) = (screen.size.0 as f32 * HALF, screen.size.1 as f32 * HALF);
    let columns = centre_gap(
        span((x - reach_x, x + reach_x), depths, half_x),
        half_x,
        band,
    );
    let rows = centre_gap(
        span((y - reach_y, y + reach_y), depths, half_y),
        half_y,
        band,
    );
    let in_front = depths.0 > MIN_W + band * (w.abs() + reach_w);
    // The larger by the kernel's `greater`: a NaN `columns` stays.
    let gap = if rows > columns { rows } else { columns };
    if in_front { gap } else { 0.0 }
}

/// The world sphere of `meshlet` under `model` the kernel culls with —
/// centre, then reach (its radius grown by the slack) — which the
/// two-phase culling also tests against the Hi-Z pyramid.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
#[doc(hidden)]
#[must_use]
pub fn meshlet_reference_sphere(model: &Mat4, meshlet: &Meshlet) -> (Vec3, f32) {
    let sphere = world_sphere(model, meshlet);
    (sphere.centre, sphere.reach)
}

/// How far `eye` sees past the meshlet's normal cone under `model`, never
/// positive for a mirrored or singular model (`cone_margin` of the
/// kernel), and the magnitude of the terms it sums.
fn cone_margin(model: &Mat4, meshlet: &Meshlet, eye: Vec3) -> (f32, f32) {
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
        return (f32::MIN, 0.0);
    }
    let scale = 1.0 / determinant.max(f32::MIN_POSITIVE);
    let local = glam::Vec3::from(rows.map(|row| glam::Vec3::dot(row, from) * scale));
    let to_centre = glam::Vec3::from(meshlet.center) - local;
    let distance = glam::Vec3::length(to_centre);
    let along = glam::Vec3::dot(to_centre, glam::Vec3::from(meshlet.cone_axis));
    let needed = meshlet.cone_cutoff * distance + meshlet.radius;
    let margin = along - needed - CONE_SLACK * (distance + meshlet.radius);
    (
        margin,
        distance + meshlet.radius + glam::Vec3::length(local),
    )
}

/// Whether the kernel keeps a meshlet whose world sphere is
/// `(centre, reach)` and whose cone margin is `cone` (with its terms'
/// magnitude): no plane of `planes` has the sphere wholly beyond it
/// (`outside_frustum` of the kernel), and the cone test, when `backface`
/// runs it, does not drop it. A nonzero `band` moves both thresholds by
/// that share of the magnitudes each test sums: toward keeping when
/// positive, toward dropping when negative.
fn survives(
    planes: &[[f32; 4]],
    (centre, reach): (Vec3, f32),
    (margin, cone_terms): (f32, f32),
    (backface, band): (bool, f32),
) -> bool {
    let outside = planes.iter().any(|&[nx, ny, nz, w]| {
        let terms = [nx * centre.x, ny * centre.y, nz * centre.z, w];
        // Summed left to right from the first term, like the kernel's dot.
        let distance: f32 = terms.iter().sum();
        let magnitude = terms.iter().map(|term| term.abs()).sum::<f32>() + reach;
        distance + reach + ROUNDING * w.abs() + band * magnitude < 0.0
    });
    !outside && !(backface && margin - band * cone_terms > 0.0)
}

/// Every pair `listed` forms against the meshlets of its level of `set`.
fn listed_pairs<'a>(
    set: &'a MeshletSet,
    listed: &'a [Vec<u32>],
) -> impl Iterator<Item = MeshletPair> + 'a {
    set.levels
        .iter()
        .zip(listed)
        .flat_map(|(meshlets, objects)| {
            objects.iter().flat_map(move |&object| {
                meshlets
                    .clone()
                    .map(move |meshlet| MeshletPair { object, meshlet })
            })
        })
}

/// What one reference run reads: the meshlets, the models by `PerObject`
/// index, the view and its planes.
struct Scene<'a> {
    /// The meshlets.
    set: &'a MeshletSet,
    /// Model of each `PerObject` index.
    models: &'a [Mat4],
    /// The view.
    view: &'a MeshletView,
    /// Its normalized planes.
    planes: [[f32; 4]; crate::gpu_culling::FRUSTUM_PLANE_COUNT],
}

impl Scene<'_> {
    /// Whether the kernel keeps `pair`, its thresholds moved by `band`
    /// (see [`survives`]).
    fn keeps(&self, pair: MeshletPair, band: f32) -> bool {
        let (model, meshlet) = (
            &self.models[pair.object as usize],
            &self.set.meshlets[pair.meshlet as usize],
        );
        let sphere = world_sphere(model, meshlet);
        let cone = cone_margin(model, meshlet, self.view.eye);
        let gap = self
            .view
            .screen
            .map_or(0.0, |screen| pixel_gap(sphere, &screen, band));
        let frame = (sphere.centre, sphere.reach);
        // A NaN gap keeps, like the kernel's `gap · switch > 0`.
        survives(&self.planes, frame, cone, (self.view.backface, band))
            && (gap.is_nan() || gap <= 0.0)
    }
}

/// The listed pairs of `set` (see [`meshlet_cull_reference`]) that
/// `select` picks from the scene, sorted.
fn sorted_pairs(
    (set, models, listed, view): (&MeshletSet, &[Mat4], &[Vec<u32>], &MeshletView),
    select: impl Fn(&Scene<'_>, MeshletPair) -> bool,
) -> Vec<MeshletPair> {
    let scene = Scene {
        set,
        models,
        view,
        planes: cull_params(&view.view_proj, 0).planes,
    };
    let mut pairs: Vec<MeshletPair> = listed_pairs(set, listed)
        .filter(|&pair| select(&scene, pair))
        .collect();
    pairs.sort_unstable();
    pairs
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
    sorted_pairs((set, models, listed, view), |scene, pair| {
        scene.keeps(pair, 0.0)
    })
}

/// The pairs of [`meshlet_cull_reference`]'s input that lie so close to a
/// test's threshold that the kernel may decide them either way: kept when
/// the thresholds move [`TIE_BAND`] toward keeping, dropped when they move
/// as far toward dropping. Sorted; the device gate allows the kernel to
/// differ from the reference on these pairs only.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
#[doc(hidden)]
#[must_use]
pub fn meshlet_cull_ties(
    set: &MeshletSet,
    models: &[Mat4],
    listed: &[Vec<u32>],
    view: &MeshletView,
) -> Vec<MeshletPair> {
    sorted_pairs((set, models, listed, view), |scene, pair| {
        scene.keeps(pair, TIE_BAND) && !scene.keeps(pair, -TIE_BAND)
    })
}
