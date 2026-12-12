//! Meshlet culling of the shared mesh batch (#235, stage 2a).
//!
//! The instance culler ([`Culler`](crate::gpu_culling::Culler)) leaves each
//! detail level a region of visible instance slots. [`MeshletCull`](crate::meshlet_cull::MeshletCull) then
//! tests every pair of a listed instance and a meshlet of its level against
//! the frustum and, where the colour pipelines cull back faces, against the
//! meshlet's normal cone (the `ornis-gpu-meshlet-cull` kernel, see its
//! crate docs), and compacts the kept pairs for one indexed draw over
//! every level:
//!
//! * a slot record per kept pair — the instance's `PerObject` index and
//!   the meshlet's index — which the vertex stage of stage 2b reads;
//! * an index block per kept pair, [`MESHLET_BLOCK_INDICES`](crate::meshlet_cull::MESHLET_BLOCK_INDICES) indices
//!   `slot · 64 + local` (short meshlets padded with degenerate triangles);
//! * a `DrawIndexedIndirectArgs` whose index count covers the written
//!   blocks.
//!
//! The meshlets come from [`MeshletSet`](ornis_assets::meshlets::MeshletSet) (`ornis-assets`), uploaded once
//! per mesh as a [`MeshletGeometry`](crate::meshlet_cull::MeshletGeometry). `meshlet_cull_reference` is the CPU
//! mirror the parity gate holds the kernel to. Nothing draws the output
//! yet: stage 2b adds the vertex stage and the frame wiring.

use std::ops::Range;

use glam::{Mat4, Vec3};
use ornis_assets::meshlets::{MAX_MESHLET_TRIANGLES, MAX_MESHLET_VERTICES, MeshletSet};
use wgpu::util::DeviceExt;

use crate::gpu_culling::{
    FRUSTUM_PLANE_COUNT, INDIRECT_ARGS_WORD_BYTES, INSTANCE_COUNT_WORD, LEVEL_ARGS_BYTES,
    cull_params,
};

mod gpu;
#[cfg(any(test, feature = "test-util"))]
mod reference;

pub use gpu::MeshletCull;
#[cfg(feature = "test-util")]
pub use gpu::MeshletSnapshot;
#[cfg(feature = "test-util")]
pub use reference::{MeshletPair, meshlet_block, meshlet_cull_reference, meshlet_cull_ties};

// The constants below mirror the `ornis-gpu-meshlet-cull` kernel's (a
// dev-dependency: the kernel crate is a shader source, not a runtime
// library); `tests.rs` pins every one of them.

/// Corners of one triangle.
const TRIANGLE_CORNERS: u32 = 3;

/// Vertex numbers one output slot owns: index `i` of a block belongs to
/// slot `i / MESHLET_SLOT_VERTICES`.
pub const MESHLET_SLOT_VERTICES: u32 = MAX_MESHLET_VERTICES as u32;

/// Indices of one kept meshlet's block.
pub const MESHLET_BLOCK_INDICES: u32 = MAX_MESHLET_TRIANGLES as u32 * TRIANGLE_CORNERS;

/// Words of one slot record (`PerObject` index, meshlet index).
pub const MESHLET_SLOT_WORDS: u32 = 2;

/// Words of one meshlet's record in [`meshlet_words`].
const META_WORDS: usize = 4;

/// Bits of one local index in a packed triangle.
const LOCAL_BITS: u32 = 8;

/// `u32` words of [`MeshletParams`] after its `vec4`s.
const PARAMS_WORDS: usize = 12;

/// Pad words at the end of [`MeshletParams`].
const PARAMS_PAD_WORDS: usize = 4;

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
    /// Output slots.
    pub capacity: u32,
    /// `1` runs the cone test.
    pub backface: u32,
    /// Output word of the first index block.
    pub indices: u32,
    /// Padding to the 16-byte uniform stride (never read).
    _pad: [u32; PARAMS_PAD_WORDS],
}

const _: () = assert!(
    std::mem::size_of::<MeshletParams>()
        == (FRUSTUM_PLANE_COUNT + 1) * std::mem::size_of::<[f32; 4]>()
            + PARAMS_WORDS * std::mem::size_of::<u32>()
);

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
    /// Output slots.
    pub capacity: u32,
}

impl MeshletFrame {
    /// The frame of `view` over a culler with `region` slots per region,
    /// into `capacity` output slots.
    #[must_use]
    pub fn new(view: &MeshletView, region: u32, capacity: u32) -> Self {
        Self {
            planes: cull_params(&view.view_proj, 0).planes,
            eye: view.eye.extend(0.0).to_array(),
            backface: u32::from(view.backface),
            region,
            capacity,
        }
    }

    /// The record of level `level`, whose meshlets are `meshlets`.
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
            capacity: self.capacity,
            backface: self.backface,
            indices: self.capacity * MESHLET_SLOT_WORDS,
            _pad: [0; PARAMS_PAD_WORDS],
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

/// Words of [`meshlet_words`] for `set`, when they fit `u32` offsets.
fn word_count(set: &MeshletSet) -> Option<u32> {
    let words = set.meshlets.len() * META_WORDS + set.triangles.len() + set.vertices.len();
    u32::try_from(words).ok()
}

/// The meshlet words the kernel reads: one record per meshlet (first word
/// of its vertices, vertex count, first word of its triangles, triangle
/// count), then every triangle packed `a | b << 8 | c << 16`, then the
/// vertex indices. The offsets wrap past `u32::MAX` words, which
/// [`MeshletGeometry::new`] refuses to upload.
#[must_use]
pub fn meshlet_words(set: &MeshletSet) -> Vec<u32> {
    let records = set.meshlets.len() * META_WORDS;
    let triangles = records as u32;
    let vertices = triangles + set.triangles.len() as u32;
    let mut words = Vec::with_capacity(records + set.triangles.len() + set.vertices.len());
    for meshlet in &set.meshlets {
        words.extend([
            vertices + meshlet.vertex_offset,
            meshlet.vertex_count,
            triangles + meshlet.triangle_offset,
            meshlet.triangle_count,
        ]);
    }
    words.extend(set.triangles.iter().map(|corners| {
        corners
            .iter()
            .rev()
            .fold(0, |word, &local| (word << LOCAL_BITS) | u32::from(local))
    }));
    words.extend_from_slice(&set.vertices);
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

/// One mesh's meshlets on the GPU: [`meshlet_words`] and
/// [`meshlet_bounds`], and the meshlet range of each detail level.
pub struct MeshletGeometry {
    /// The meshlet words.
    pub(crate) words: wgpu::Buffer,
    /// The meshlet bounds.
    pub(crate) bounds: wgpu::Buffer,
    /// Meshlet range of each level, finest first.
    pub(crate) levels: Vec<Range<u32>>,
}

impl MeshletGeometry {
    /// Uploads `set`; [`None`] when it holds no meshlet (a mesh the split
    /// could not handle draws without meshlets) or more words than `u32`
    /// offsets reach.
    ///
    /// A level of more meshlets than the device's workgroup limit per
    /// dimension (65 535 by default) is culled in several dispatches.
    // qual:api — the frame wiring of stage 2b calls it; until then the
    // meshlet parity gate (separate crate root) does.
    #[must_use]
    pub fn new(device: &wgpu::Device, set: &MeshletSet) -> Option<Self> {
        Some(set)
            .filter(|set| !set.meshlets.is_empty() && word_count(set).is_some())
            .map(|set| Self {
                words: storage(
                    device,
                    "meshlet words",
                    bytemuck::cast_slice(&meshlet_words(set)),
                ),
                bounds: storage(
                    device,
                    "meshlet bounds",
                    bytemuck::cast_slice(&meshlet_bounds(set)),
                ),
                levels: set.levels.clone(),
            })
    }
}

/// A read-only storage buffer holding `contents`.
fn storage(device: &wgpu::Device, label: &str, contents: &[u8]) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents,
        usage: wgpu::BufferUsages::STORAGE,
    })
}

#[cfg(test)]
mod tests;
