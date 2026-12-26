//! CPU reference of the `ornis-gpu-meshlet-cull` kernel (#235, stage 2):
//! the same tests with the same slack and rounding bounds, summed in the
//! same order. The device gate checks the kernel's kept pairs and index
//! blocks against it.

use glam::{Mat4, Vec3};
use ornis_assets::cluster_dag::ClusterLod;
use ornis_assets::meshlets::{Meshlet, MeshletSet};

use super::MeshletView;
use crate::gpu_culling::cull_params_with_detail_ex;

mod lod;
mod pixel;

/// Growth of a world sphere's radius (`SPHERE_SLACK` of the kernel).
pub(super) const SPHERE_SLACK: f32 = 1.0 / 256.0;
/// Rounding bound per unit of the terms' magnitudes (`ROUNDING`).
pub(super) const ROUNDING: f32 = 1.0 / 1_048_576.0;
/// Margin of the cone test (`CONE_SLACK`).
pub(super) const CONE_SLACK: f32 = 1.0 / 128.0;
/// Snapping slack of the pixel test in pixels (`SNAP_SLACK`).
pub(super) const SNAP_SLACK: f32 = 0.0625;
/// Half-width of the band around a test's threshold, relative to the
/// magnitudes the test sums, inside which the kernel's float evaluation
/// may reach the other verdict ([`meshlet_cull_ties`]): `2⁻¹⁴`, 512
/// roundings of an `f32` term.
pub(super) const TIE_BAND: f32 = 1.0 / 16_384.0;
/// Share of the magnitudes a LOD margin sums by which the kernel's LOD
/// tests lean toward keeping (`ornis_gpu_cluster_lod::KEEP_BAND`): `2⁻¹⁸`.
pub(super) const KEEP_BAND: f32 = 1.0 / 262_144.0;

/// The LOD bounds of a set that is not a DAG's: no LOD test.
const NO_LODS: &[ClusterLod] = &[];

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
/// index, the instances listed per level, the view, and the meshlets' LOD
/// bounds when they are a DAG's clusters.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct MeshletReferenceInput<'a> {
    /// The meshlets.
    pub set: &'a MeshletSet,
    /// The LOD bounds of each meshlet, in meshlet order, when the meshlets
    /// are a cluster DAG's clusters (`ClusterDag::lods`); empty skips the
    /// LOD test.
    pub lods: &'a [ClusterLod],
    /// Model of each `PerObject` index.
    pub models: &'a [Mat4],
    /// The instances listed per level, by `PerObject` index.
    pub listed: &'a [Vec<u32>],
    /// The view; with LOD bounds it has to carry a LOD scale.
    pub view: &'a MeshletView,
}

/// A reference run: the meshlets, the models, the view and its planes,
/// and the LOD test's bounds and view when it runs.
struct Scene<'a> {
    /// The meshlets.
    set: &'a MeshletSet,
    /// Model of each `PerObject` index.
    models: &'a [Mat4],
    /// The view.
    view: &'a MeshletView,
    /// Its normalized planes.
    planes: [[f32; 4]; crate::gpu_culling::FRUSTUM_PLANE_COUNT],
    /// The LOD bounds of each meshlet and the view's LOD cut; [`None`]
    /// skips the LOD test.
    lod: Option<(&'a [ClusterLod], lod::LodView)>,
}

impl<'a> Scene<'a> {
    /// The run of `input`.
    ///
    /// # Panics
    ///
    /// When `input` has LOD bounds but not one per meshlet, or its view no
    /// finite eye and LOD scale (`has_lod_cut`): the reference
    /// does not skip the test on bad data.
    fn new(input: &MeshletReferenceInput<'a>) -> Self {
        let MeshletReferenceInput {
            set, lods, view, ..
        } = *input;
        let lod = (!lods.is_empty()).then(|| {
            assert_eq!(lods.len(), set.meshlets.len(), "one LOD bound per meshlet");
            let cut = super::dag::has_lod_cut(view);
            assert!(cut, "a DAG's view carries a finite eye and LOD scale");
            let lod_scale = view.lod_scale.unwrap_or_default();
            let eye = view.eye;
            (lods, lod::LodView { eye, lod_scale })
        });
        Self {
            set,
            models: input.models,
            view,
            planes: cull_params_with_detail_ex(
                &view.view_proj,
                0,
                crate::DetailCulling::OFF,
                view.reverse_z,
            )
            .planes,
            lod,
        }
    }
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
            .map_or(0.0, |screen| pixel::pixel_gap(sphere, &screen, band));
        let frame = (sphere.centre, sphere.reach);
        let cut = self
            .lod
            .is_none_or(|(lods, view)| lod::draws(model, &lods[pair.meshlet as usize], view, band));
        // Only a positive gap drops, as in the kernel (`gap · switch > 0`);
        // the host's finite inputs make no NaN gap.
        cut && survives(&self.planes, frame, cone, (self.view.backface, band))
            && (gap.is_nan() || gap <= 0.0)
    }
}

/// The listed pairs of `input` (see [`meshlet_cull_reference`]) that
/// `select` picks from its scene, sorted.
fn sorted_pairs(
    input: &MeshletReferenceInput<'_>,
    select: impl Fn(&Scene<'_>, MeshletPair) -> bool,
) -> Vec<MeshletPair> {
    let scene = Scene::new(input);
    let mut pairs: Vec<MeshletPair> = listed_pairs(input.set, input.listed)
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
    sorted_pairs(&without_lods(set, models, listed, view), is_kept)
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
    sorted_pairs(&without_lods(set, models, listed, view), is_tie)
}

/// The input of a set that is not a DAG's: no LOD test.
fn without_lods<'a>(
    set: &'a MeshletSet,
    models: &'a [Mat4],
    listed: &'a [Vec<u32>],
    view: &'a MeshletView,
) -> MeshletReferenceInput<'a> {
    MeshletReferenceInput {
        set,
        lods: NO_LODS,
        models,
        listed,
        view,
    }
}

/// [`meshlet_cull_reference`] with the LOD test of `input.lods` (the
/// geometry of `crate::meshlet_cull::cluster_dag_meshlets`, every cluster
/// in the first level): the pairs the kernel keeps, each listed instance
/// drawing only the clusters of its LOD cut for the view.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
///
/// # Panics
///
/// When `input.lods` is not empty and not one bound per meshlet, or the
/// view carries no finite eye and LOD scale with them.
#[doc(hidden)]
#[must_use]
pub fn meshlet_cull_dag_reference(input: &MeshletReferenceInput<'_>) -> Vec<MeshletPair> {
    sorted_pairs(input, is_kept)
}

/// [`meshlet_cull_ties`] of [`meshlet_cull_dag_reference`]'s input: the
/// LOD test's thresholds move by the band too.
///
/// `#[doc(hidden)]`: public only for the device gate, not a stable API.
///
/// # Panics
///
/// As [`meshlet_cull_dag_reference`].
#[doc(hidden)]
#[must_use]
pub fn meshlet_cull_dag_ties(input: &MeshletReferenceInput<'_>) -> Vec<MeshletPair> {
    sorted_pairs(input, is_tie)
}

/// Whether the kernel keeps `pair` of `scene`.
fn is_kept(scene: &Scene<'_>, pair: MeshletPair) -> bool {
    scene.keeps(pair, 0.0)
}

/// Whether the kernel may decide `pair` of `scene` either way: kept with
/// the thresholds [`TIE_BAND`] toward keeping, dropped with them as far
/// toward dropping.
fn is_tie(scene: &Scene<'_>, pair: MeshletPair) -> bool {
    scene.keeps(pair, TIE_BAND) && !scene.keeps(pair, -TIE_BAND)
}
