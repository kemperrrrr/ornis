//! Meshlet culling of the shared mesh batch (#235, stage 2).
//!
//! The instance culler ([`Culler`]) leaves each detail level a region of
//! visible instance slots. [`MeshletCull`] then tests every pair of a
//! listed instance and a meshlet of its level against the frustum, where
//! the colour pipelines cull back faces against the meshlet's normal cone,
//! and on a single-sample target ([`MeshletScreen`]) against the pixel
//! centres (the `ornis-gpu-meshlet-cull` kernel, see its crate docs), and
//! appends each kept pair's instance to its meshlet's instance list:
//!
//! * one list per meshlet, [`MeshletFrame::list_stride`] words apart (a
//!   region's room, rounded up to the storage offset alignment when each
//!   list binds on its own), holding
//!   the kept instances' `PerObject` indices in no fixed order;
//! * one `DrawIndexedIndirectArgs` per meshlet over its static triangles in
//!   [`meshlet_indices`] (the mesh's own vertex numbers), whose instance
//!   count the kernel counts up — the template [`meshlet_draws`] fills it
//!   once per geometry, and the args entry resets the counts (and sets the
//!   first instances) every frame.
//!
//! The renderer draws the meshlets with the g-buffer's indirect vertex
//! entry, the lists bound as the visible list: the instance draw of the
//! culler's levels, at meshlet granularity — one multi-draw over all the
//! lists, each record's first instance at its list, on a device with
//! [`MESHLET_DRAW_FEATURES`]; else one draw per meshlet over its own list.
//!
//! Each dispatch is sized on the GPU from its level's listed instance
//! count (the kernel's `cs_main_meshlet_args`), not from the region's
//! capacity.
//!
//! The meshlets come from [`MeshletSet`] (`ornis-assets`), uploaded once
//! per mesh as a [`MeshletGeometry`] — or, for the DAG LOD of #385, from
//! the clusters of a `ClusterDag` ([`MeshletGeometry::of_cluster_dag`]):
//! every cluster of the DAG in one level, its LOD records after the
//! bounds, and the kernel draws of each listed instance only the clusters
//! of its LOD cut for the eye ([`meshlet_lod_scale`]), instead
//! of whole mesh levels picked per instance. `meshlet_cull_reference` is the CPU
//! mirror the parity gate holds the kernel to. The renderer draws the
//! output in the g-buffer pass when meshlet culling is on (stage 2b, see
//! [`Renderer3D::set_meshlet_culling`]).
//!
//! [`MESHLET_DRAW_FEATURES`]: crate::meshlet_cull::MESHLET_DRAW_FEATURES
//!
//! [`Culler`]: crate::gpu_culling::Culler
//! [`MeshletCull`]: crate::meshlet_cull::MeshletCull
//! [`MeshletScreen`]: crate::meshlet_cull::MeshletScreen
//! [`MeshletFrame::list_stride`]: crate::meshlet_cull::MeshletFrame::list_stride
//! [`meshlet_indices`]: crate::meshlet_cull::meshlet_indices
//! [`meshlet_draws`]: crate::meshlet_cull::meshlet_draws
//! [`MeshletSet`]: ornis_assets::meshlets::MeshletSet
//! [`MeshletGeometry`]: crate::meshlet_cull::MeshletGeometry
//! [`MeshletGeometry::of_cluster_dag`]: crate::meshlet_cull::MeshletGeometry::of_cluster_dag
//! [`meshlet_lod_scale`]: crate::meshlet_cull::meshlet_lod_scale
//! [`Renderer3D::set_meshlet_culling`]: crate::Renderer3D::set_meshlet_culling

use std::ops::Range;

use glam::{Mat4, Vec3};
use ornis_assets::meshlets::MeshletSet;
use wgpu::util::DeviceExt;

use crate::gpu_culling::{
    FRUSTUM_PLANE_COUNT, INDIRECT_ARGS_WORD_BYTES, INSTANCE_COUNT_WORD, LEVEL_ARGS_BYTES,
    cull_params_with_detail_ex,
};

mod dag;
mod gpu;
#[cfg(any(test, feature = "test-util"))]
mod reference;
mod topology;

pub(crate) use dag::culls_under;
pub use dag::{CLUSTER_LOD_THRESHOLD, cluster_dag_meshlets, meshlet_lod_scale};
pub use topology::{MeshletTopology, meshlet_topology};

pub(crate) use gpu::MeshletDraws;
pub use gpu::{
    AUTO_WALK_PAIRS, DagWalkMode, MeshletCull, MeshletOcclusionView, MeshletStats, StreamDraw,
    TriangleStreamConfig,
};
#[cfg(feature = "test-util")]
pub use gpu::{MeshletSnapshot, MeshletStreamSnapshot};
#[cfg(all(test, not(feature = "test-util")))]
pub(crate) use reference::meshlet_cull_reference;
#[cfg(feature = "test-util")]
pub use reference::{
    MeshletPair, MeshletReferenceInput, meshlet_cull_dag_reference, meshlet_cull_dag_ties,
    meshlet_cull_reference, meshlet_cull_ties, meshlet_reference_sphere,
};

// The constants below mirror the `ornis-gpu-meshlet-cull` kernel's (a
// dev-dependency: the kernel crate is a shader source, not a runtime
// library); `tests.rs` pins every one of them.

/// Corners of one triangle.
pub(crate) const TRIANGLE_CORNERS: u32 = 3;

/// Words of one meshlet's draw record (a `DrawIndexedIndirectArgs`).
pub const MESHLET_DRAW_WORDS: usize = 5;

/// Device features the meshlet draw uses when the adapter has them:
/// `INDIRECT_FIRST_INSTANCE` lets one multi-draw draw every meshlet (each
/// record's first instance selects its list); without it, each meshlet
/// binds its own list and draws on its own. Request them (intersected
/// with the adapter's) when creating the device.
pub const MESHLET_DRAW_FEATURES: wgpu::Features = wgpu::Features::INDIRECT_FIRST_INSTANCE;

/// Scalar words of [`MeshletParams`] after its leading `vec4`s.
const PARAMS_WORDS: usize = 16;

/// Columns of a view-projection.
const VIEW_PROJ_COLUMNS: usize = 4;

/// Workgroups per dispatch dimension every device supports (the WebGPU
/// default of `max_compute_workgroups_per_dimension`).
const DEFAULT_GROUP_LIMIT: u32 = 65_535;

/// Words between two levels' records in the culler's args buffer.
const LEVEL_ARGS_WORDS: u32 = (LEVEL_ARGS_BYTES / INDIRECT_ARGS_WORD_BYTES) as u32;

/// One level's dispatch record, laid out like the kernel's
/// `MeshletParams` (see the field docs there).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct MeshletParams {
    /// Normalized frustum planes (`xyz` normal, `w` distance); a
    /// non-finite one is `(0, 0, 0, f32::MAX)`, which keeps everything.
    pub planes: [[f32; 4]; FRUSTUM_PLANE_COUNT],
    /// World-space eye (`w` unused).
    pub eye: [f32; 4],
    /// The level's first slot in the culler's visible list.
    pub region_first: u32,
    /// Word of the level's instance count in the culler's args.
    pub count_word: u32,
    /// Slots of one culler region (the count is clamped to it).
    pub region: u32,
    /// The level's first meshlet.
    pub first_meshlet: u32,
    /// The level's meshlet count.
    pub meshlets: u32,
    /// Words between two meshlets' instance lists.
    pub list_stride: u32,
    /// `1` runs the cone test.
    pub backface: u32,
    /// The record's index in the record buffer (where `cs_main_meshlet_args` writes
    /// its dispatch).
    pub record: u32,
    /// The device's workgroup limit per dispatch dimension.
    pub group_limit: u32,
    /// Words between two meshlets' first instances: the list stride when
    /// one multi-draw draws every meshlet, `0` when each binds its own list.
    pub base_stride: u32,
    /// The colour target's width in pixels; `0` skips the pixel test.
    pub width: u32,
    /// The colour target's height in pixels.
    pub height: u32,
    /// Word of meshlet `0`'s LOD record in the bounds buffer; `0` skips
    /// the LOD test (see [`MeshletGeometry::of_cluster_dag`]).
    pub lod_first: u32,
    /// The view's LOD scale (see [`MeshletView::lod_scale`]).
    pub lod_scale: f32,
    /// `[reverse_z, 0]`: `reverse_z` is `1` when the scene camera uses
    /// reverse-Z near (`w − z`); the second word pads the view-projection
    /// to a `vec4` boundary.
    pub padding: [u32; 2],
    /// The view-projection the vertex stage draws with, which the pixel
    /// test projects through (columns).
    pub view_proj: [[f32; 4]; VIEW_PROJ_COLUMNS],
}

const _: () = assert!(
    std::mem::size_of::<MeshletParams>()
        == (FRUSTUM_PLANE_COUNT + 1 + VIEW_PROJ_COLUMNS) * std::mem::size_of::<[f32; 4]>()
            + PARAMS_WORDS * std::mem::size_of::<u32>()
);

/// The target the meshlets are drawn into, for the pixel test: a meshlet
/// whose world sphere covers no pixel centre of it drops (single-sample
/// targets only).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletScreen {
    /// The view-projection the vertex stage draws with (jittered when the
    /// frame is).
    pub view_proj: Mat4,
    /// The target's width and height in pixels.
    pub size: (u32, u32),
}

/// What the meshlet pass needs of the frame's view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletView {
    /// View-projection the frustum planes come from.
    pub view_proj: Mat4,
    /// World-space eye.
    pub eye: Vec3,
    /// Whether the cone test runs: only when every colour pipeline drawing
    /// the meshlets culls back faces and the projection is a perspective
    /// one (the cone test assumes a finite eye).
    pub backface: bool,
    /// The single-sample target of the pixel test; [`None`] skips it
    /// (multisampled targets).
    pub screen: Option<MeshletScreen>,
    /// The pixels one world unit covers at distance one over the largest
    /// error a drawn cluster may show, in pixels: the LOD cut of a cluster
    /// DAG's geometry (see [`meshlet_lod_scale`]); unused by other
    /// geometry. A DAG's geometry is not culled under a view without a
    /// finite one of zero or more ([`None`] is [`MeshletView::of_camera`]'s)
    /// or without a finite [`eye`](Self::eye): there is no silent fallback
    /// to its roots. `Some(0.0)` draws the roots on purpose.
    pub lod_scale: Option<f32>,
    /// Scene camera uses reverse-Z frustum planes.
    pub reverse_z: bool,
}

impl MeshletView {
    /// The view of a camera's `view_proj`, the eye recovered from it: the
    /// point the projection sends to `w = 0` at the image centre. The cone
    /// test runs when `backface` (every colour pipeline drawing the
    /// meshlets culls back faces) and the projection is a perspective one
    /// with a finite eye; an orthographic one keeps every face.
    #[must_use]
    pub fn of_camera(view_proj: Mat4, backface: bool) -> Self {
        // An orthographic (or singular) matrix leaves `w = 0` (or NaN): no
        // finite eye.
        let centre = Mat4::inverse(&view_proj) * glam::Vec4::Z;
        let eye = glam::Vec4::truncate(centre) / centre.w;
        let finite = eye.is_finite();
        Self {
            view_proj,
            eye: if finite { eye } else { Vec3::ZERO },
            backface: backface && finite,
            screen: None,
            lod_scale: None,
            reverse_z: false,
        }
    }

    /// [`Self::of_camera`] with reverse-Z frustum planes when `reverse_z`.
    #[must_use]
    pub fn of_camera_ex(view_proj: Mat4, backface: bool, reverse_z: bool) -> Self {
        Self {
            reverse_z,
            ..Self::of_camera(view_proj, backface)
        }
    }

    /// This view with the pixel test against `screen`.
    #[must_use]
    pub fn with_screen(self, screen: MeshletScreen) -> Self {
        Self {
            screen: Some(screen),
            ..self
        }
    }
}

/// The part of every level's [`MeshletParams`] one frame shares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshletFrame {
    /// Normalized frustum planes of the view.
    pub planes: [[f32; 4]; FRUSTUM_PLANE_COUNT],
    /// World-space eye (`w` unused).
    pub eye: [f32; 4],
    /// `1` runs the cone test.
    pub backface: u32,
    /// Slots of one culler region: level `L` lists from slot `L · region`.
    pub region: u32,
    /// Words between two meshlets' instance lists (at least `region`).
    pub list_stride: u32,
    /// The device's workgroup limit per dispatch dimension.
    pub group_limit: u32,
    /// Words between two meshlets' first instances (see
    /// [`MeshletParams::base_stride`]).
    pub base_stride: u32,
    /// The pixel test's target size, `(0, 0)` without the test.
    pub size: (u32, u32),
    /// The pixel test's view-projection (columns).
    pub view_proj: [[f32; 4]; VIEW_PROJ_COLUMNS],
    /// Word of meshlet `0`'s LOD record in the bounds, `0` without (the
    /// geometry's, see [`MeshletParams::lod_first`]).
    pub lod_first: u32,
    /// The view's LOD scale; `0` without one (only geometry without LOD
    /// records is culled then).
    pub lod_scale: f32,
    /// Scene camera uses reverse-Z (`1` reverse, `0` standard).
    pub reverse_z: bool,
}

impl MeshletFrame {
    /// The frame of `view` over a culler with `region` slots per region,
    /// its meshlets' lists `list_stride` words apart (at least `region`),
    /// under the workgroup limit every device supports (a device of a
    /// higher one raises [`Self::group_limit`]), every meshlet drawn from
    /// instance `0` (one multi-draw sets [`Self::base_stride`]), without
    /// LOD records (a DAG's geometry sets [`Self::lod_first`]).
    #[must_use]
    pub fn new(view: &MeshletView, region: u32, list_stride: u32) -> Self {
        let screen = view.screen.map_or(((0, 0), Mat4::ZERO), |screen| {
            (screen.size, screen.view_proj)
        });
        Self {
            planes: cull_params_with_detail_ex(
                &view.view_proj,
                0,
                crate::DetailCulling::OFF,
                view.reverse_z,
            )
            .planes,
            eye: view.eye.extend(0.0).to_array(),
            backface: u32::from(view.backface),
            region,
            list_stride: list_stride.max(region),
            group_limit: DEFAULT_GROUP_LIMIT,
            base_stride: 0,
            size: screen.0,
            view_proj: screen.1.to_cols_array_2d(),
            lod_first: 0,
            lod_scale: view.lod_scale.unwrap_or(0.0),
            reverse_z: view.reverse_z,
        }
    }

    /// The record of level `level`, whose meshlets are `meshlets`, as the
    /// record buffer's first (see [`MeshletParams::record`]).
    #[must_use]
    pub fn level(&self, level: u32, meshlets: &Range<u32>) -> MeshletParams {
        MeshletParams {
            planes: self.planes,
            eye: self.eye,
            region_first: level * self.region,
            count_word: level * LEVEL_ARGS_WORDS + INSTANCE_COUNT_WORD as u32,
            region: self.region,
            first_meshlet: meshlets.start,
            meshlets: meshlets.end - meshlets.start,
            list_stride: self.list_stride,
            backface: self.backface,
            record: 0,
            group_limit: self.group_limit,
            base_stride: self.base_stride,
            width: self.size.0,
            height: self.size.1,
            lod_first: self.lod_first,
            lod_scale: self.lod_scale,
            padding: [u32::from(self.reverse_z), 0],
            view_proj: self.view_proj,
        }
    }
}

/// The meshlet ranges, at most `rows` meshlets each (at least one), that
/// cover `meshlets` in order: one dispatch each, as a dispatch has at most
/// `rows` workgroup rows (the device's workgroup limit per dimension).
pub(crate) fn meshlet_chunks(meshlets: &Range<u32>, rows: u32) -> impl Iterator<Item = Range<u32>> {
    let (end, rows) = (meshlets.end, rows.max(1));
    (meshlets.start..end)
        .step_by(rows as usize)
        .map(move |start| start..end.min(start.saturating_add(rows)))
}

/// Meshlets of `set`, when it holds some and its [`meshlet_indices`] fit
/// `u32` offsets.
fn meshlet_count(set: &MeshletSet) -> Option<u32> {
    let indices = set.triangles.len().checked_mul(TRIANGLE_CORNERS as usize)?;
    u32::try_from(indices).ok()?;
    u32::try_from(set.meshlets.len())
        .ok()
        .filter(|&meshlets| meshlets > 0)
}

/// The meshlet-ordered index buffer of `set`: each meshlet's triangles in
/// the mesh's own vertex numbers (the levels' base vertices included),
/// meshlet after meshlet.
///
/// # Panics
///
/// When `set` is malformed: a meshlet's triangle or vertex offset past the
/// end of `set.triangles` or `set.vertices`, or a local vertex past them
/// (a [`MeshletSet`] from `ornis-assets` never is).
#[must_use]
pub fn meshlet_indices(set: &MeshletSet) -> Vec<u32> {
    set.meshlets
        .iter()
        .flat_map(|meshlet| {
            let triangles = meshlet.triangle_offset as usize..;
            let vertices = &set.vertices[meshlet.vertex_offset as usize..];
            set.triangles[triangles]
                .iter()
                .take(meshlet.triangle_count as usize)
                .flatten()
                .map(move |&local| vertices[usize::from(local)])
        })
        .collect()
}

/// The draw buffer before a frame: one `DrawIndexedIndirectArgs` per
/// meshlet of `set` over its triangles in [`meshlet_indices`], no instance
/// yet. Counts and offsets wrap past `u32::MAX` indices (in every build),
/// which [`MeshletGeometry::new`] refuses to upload.
#[must_use]
pub fn meshlet_draws(set: &MeshletSet) -> Vec<u32> {
    let mut words = Vec::with_capacity(set.meshlets.len() * MESHLET_DRAW_WORDS);
    let mut first_index = 0u32;
    for meshlet in &set.meshlets {
        let index_count = meshlet.triangle_count.wrapping_mul(TRIANGLE_CORNERS);
        words.extend([index_count, 0, first_index, 0, 0]);
        first_index = first_index.wrapping_add(index_count);
    }
    words
}

/// The meshlet bounds the kernel reads: per meshlet the sphere centre and
/// radius, then the cone axis and cutoff.
#[must_use]
pub fn meshlet_bounds(set: &MeshletSet) -> Vec<f32> {
    set.meshlets
        .iter()
        .flat_map(|meshlet| {
            let [x, y, z] = meshlet.center;
            let [ax, ay, az] = meshlet.cone_axis;
            [x, y, z, meshlet.radius, ax, ay, az, meshlet.cone_cutoff]
        })
        .collect()
}

/// One mesh's meshlets on the GPU: [`meshlet_indices`], the
/// [`meshlet_draws`] template, [`meshlet_bounds`], and the meshlet range
/// of each detail level.
pub struct MeshletGeometry {
    /// The meshlet-ordered index buffer.
    pub(crate) indices: wgpu::Buffer,
    /// The draw buffer's reset, copied in before every culling.
    pub(crate) draws: wgpu::Buffer,
    /// The meshlet bounds.
    pub(crate) bounds: wgpu::Buffer,
    /// Meshlet range of each level, finest first.
    pub(crate) levels: Vec<Range<u32>>,
    /// The meshlets' topology for the triangle stream, once
    /// [`upload_topology`](Self::upload_topology) uploaded it.
    pub(crate) topology: Option<StreamTopology>,
    /// One past the largest vertex index the meshlets reference: the
    /// vertices a mesh must hold to be drawn through them.
    pub(crate) vertex_span: u32,
    /// Word of meshlet `0`'s LOD record in [`Self::bounds`]; `0` without
    /// (see [`Self::of_cluster_dag`]).
    pub(crate) lod_first: u32,
    /// A cluster DAG's hierarchy, which the culling walks (see
    /// [`Self::of_cluster_dag`]).
    pub(crate) tree: Option<dag::DagTree>,
}

impl MeshletGeometry {
    /// Uploads `set`; [`None`] when it holds no meshlet (a mesh the split
    /// could not handle draws without meshlets) or more indices than `u32`
    /// offsets reach. The triangle stream's topology is not uploaded (see
    /// [`upload_topology`](Self::upload_topology)): a culling without the
    /// stream does not pay for it.
    ///
    /// A level of more meshlets than the device's workgroup limit per
    /// dimension (65 535 by default) is culled in several dispatches.
    ///
    /// # Panics
    ///
    /// When `set` is malformed (see [`meshlet_indices`]).
    #[must_use]
    pub fn new(device: &wgpu::Device, set: &MeshletSet) -> Option<Self> {
        meshlet_count(set).and_then(|_| Self::upload(device, set, &[]))
    }

    /// Uploads the topology of `set` — the set this geometry was made of —
    /// the triangle stream reads (about a third of the meshlet indices'
    /// size); the stream does not run over a geometry without it. Whether
    /// `set` has one (see [`meshlet_topology`]).
    pub fn upload_topology(&mut self, device: &wgpu::Device, set: &MeshletSet) -> bool {
        self.topology = meshlet_topology(set).map(|topology| StreamTopology {
            buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("meshlet topology"),
                contents: bytemuck::cast_slice(&topology.words),
                usage: wgpu::BufferUsages::STORAGE,
            }),
            at: (topology.triangles_at, topology.vertices_at),
        });
        self.topology.is_some()
    }

    /// Uploads `set`, the LOD records `lods` after its bounds (none: no LOD
    /// test); [`None`] when the bounds and records pass `u32` words, which
    /// the kernel indexes them by.
    fn upload(device: &wgpu::Device, set: &MeshletSet, lods: &[f32]) -> Option<Self> {
        let upload = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let mut bounds = meshlet_bounds(set);
        let records_at = u32::try_from(bounds.len()).ok()?;
        bounds.extend_from_slice(lods);
        // The kernel indexes every word, the last record's included.
        u32::try_from(bounds.len()).ok()?;
        let lod_first = if lods.is_empty() { 0 } else { records_at };
        let indices = meshlet_indices(set);
        Some(Self {
            indices: upload(
                "meshlet indices",
                bytemuck::cast_slice(&indices),
                INDEX_USAGE,
            ),
            draws: upload(
                "meshlet draws",
                bytemuck::cast_slice(&meshlet_draws(set)),
                wgpu::BufferUsages::COPY_SRC,
            ),
            bounds: upload(
                "meshlet bounds",
                bytemuck::cast_slice(&bounds),
                wgpu::BufferUsages::STORAGE,
            ),
            levels: set.levels.clone(),
            topology: None,
            vertex_span: vertex_span(set),
            lod_first,
            tree: None,
        })
    }
}

/// The meshlets' topology on the device (see [`meshlet_topology`]).
pub(crate) struct StreamTopology {
    /// The topology's words.
    pub(crate) buffer: wgpu::Buffer,
    /// Words of its first triangle and first meshlet vertex.
    pub(crate) at: (u32, u32),
}

/// Usage of the meshlet-ordered index buffer.
const INDEX_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::INDEX;

/// One past the largest vertex index of `set` (`0` without vertices).
fn vertex_span(set: &MeshletSet) -> u32 {
    set.vertices
        .iter()
        .max()
        .map_or(0, |&last| last.saturating_add(1))
}

#[cfg(test)]
mod tests;
