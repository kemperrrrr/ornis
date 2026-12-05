//! Morph targets ("blend shapes") on the GPU render path (issue #153).
//!
//! The CPU reference is [`ornis_animation::apply_morphs`]; this module stages
//! the morph payload for upload, defines the record layout the shader reads,
//! and owns the compute pre-pass that applies it. The two paths stay at
//! parity. **Application order: morphs before skinning** — morph the bind pose,
//! then apply linear-blend skinning, matching
//! [`ornis_animation::skin_vertices`] fed with morphed inputs.
//!
//! # GPU application: compute pre-pass (chosen over in-vertex-stage)
//!
//! Morph deltas are per *vertex-slot*. A **compute pre-pass** over the raw
//! arrays applies each slot's morph **once** per instance instead of once per
//! triangle occurrence in an indexed draw: one invocation per vertex reads the
//! base row, the deltas and the per-instance weights, and writes the morphed
//! row. Two things follow from that:
//!
//! * classic, skinned, forward and shadow pipelines read the output vertex
//!   buffer unchanged, so one morphed buffer serves the colour **and** the
//!   depth pass of the same draw (a shadow follows the deformation for free);
//! * a vertex stage could not do this job at all: `@builtin(vertex_index)` in
//!   an indexed draw is the **index value**, not the slot, so the stage would
//!   have to bind the index buffer as storage to find each vertex's delta.
//!
//! The pass itself is `ornis-gpu-morph` (stable Rust → LLVM IR → WGSL, see
//! AGENTS.md); [`MORPH_ENTRY`] is its entry point and the checked-in
//! `shaders/morph_generated.wgsl` its artifact. A `weights == 0` instance
//! produces output **bit-for-bit** identical to the base: the shader takes a
//! pure copy path with no arithmetic, matching
//! [`ornis_animation::apply_morphs`]. Normals and tangents are renormalized
//! after morphing (a degenerate result keeps the base direction).
//!
//! # Wasm / WebGPU limits
//!
//! `maxStorageBuffersPerShaderStage` is `8` in `wgpu::Limits::default()` (the
//! WebGPU downlevel baseline). The pre-pass uses three storage bindings of its
//! own plus one uniform — base rows, the morph record, output rows — which is
//! well inside that budget, and the whole morph payload lives in a **single**
//! storage buffer so a draw never binds more than one of it. Active targets are
//! capped at [`MAX_ACTIVE_MORPHS`] and staged dense, so no new device limit is
//! required on WebGPU/wasm.
//!
//! # Layout (single `morph` storage buffer, `u32` words)
//!
//! Per-instance record, active targets selected **top-N by weight** via
//! [`select_active_morphs`], `N ≤ MAX_ACTIVE_MORPHS`. Deltas are stored **SoA
//! per target**, dense:
//!
//! ```text
//! record:  [active_count, vertex_count, 0, 0,
//!           (weight, pos·V, norm·V, tan·V),   ← target 0
//!           (weight, pos·V, norm·V, tan·V),   ← target 1
//!           …]
//! ```
//!
//! `vertex_count` sits in the record so the shader can stride the deltas; the
//! dispatch params carry the same count for the bounds check.

use crate::mesh::Vertex;
use ornis_animation::MorphTarget;
use ornis_animation::select_active_morphs;

pub use ornis_animation::MAX_ACTIVE_MORPHS;
pub use ornis_animation::apply_morphs;
pub use ornis_animation::select_active_morphs as select_active;

/// Entry point of the translated morph pre-pass (`ornis-gpu-morph`).
pub const MORPH_ENTRY: &str = "cs_main";

/// Word index inside a per-instance record of `active_count`.
pub const MORPH_ACTIVE_COUNT_WORD: u32 = 0;
/// Word index inside a per-instance record of `vertex_count`.
pub const MORPH_VERTEX_COUNT_WORD: u32 = 1;
/// Header words before the active-target list.
pub const MORPH_HEADER_WORDS: u32 = 4;
/// Words per active target: `weight`, then `vertex_count·9` delta words
/// (position×3, normal×3, tangent×3, dense SoA per target).
pub const MORPH_TARGET_HEADER_WORDS: u32 = 1;
/// Scalar words per vertex across position+normal+tangent deltas.
pub const MORPH_DELTA_WORDS_PER_VERTEX: u32 = 9;

/// Sentinel `morph_offset` meaning "no morph for this instance".
pub const MORPH_OFFSET_NONE: u32 = u32::MAX;

/// Bytes per record word.
const WORD_BYTES: u64 = 4;

/// Bind-group bindings of the pre-pass, as the translated module declares them.
const BASE_BINDING: u32 = 0;
/// The staged morph record.
const RECORD_BINDING: u32 = 1;
/// The morphed output rows.
const OUTPUT_BINDING: u32 = 2;
/// The dispatch params.
const PARAMS_BINDING: u32 = 3;

/// Invocations per workgroup: the kernel's `@workgroup_size(64)`.
const WORKGROUP: u32 = 64;

/// Zero delta for a missing per-vertex entry.
const NO_DELTA: [f32; 3] = [0.0; 3];

/// Row width in words of a classic [`Vertex`] (position, normal, uv, tangent,
/// handedness).
pub const VERTEX_WORDS: u32 = 13;
/// Row width in words of a `SkinnedVertex` (classic prefix plus joints and
/// influence weights).
pub const SKINNED_VERTEX_WORDS: u32 = 21;

const _: () = {
    assert!(std::mem::size_of::<Vertex>() == VERTEX_WORDS as usize * 4);
};

/// The translated morph pre-pass module (checked in, `--check`ed in CI).
pub fn wgsl_source() -> String {
    include_str!("shaders/morph_generated.wgsl").to_string()
}

/// One staged per-instance morph record packed for upload.
#[derive(Debug, Clone, PartialEq)]
pub struct StagedMorph {
    /// Words appended to the `morph` storage buffer.
    ///
    /// They are `u32` words, not `f32`: the record mixes the two header counts
    /// with the weights and deltas, and the shader reads one `array<u32>` so a
    /// count cannot be mistaken for a float. Deltas and weights are stored as
    /// their `f32` bit patterns.
    pub words: Vec<u32>,
    /// Word offset (`morph_offset`) into `morph_storage`, or
    /// [`MORPH_OFFSET_NONE`] when nothing active.
    pub offset: u32,
}

/// Stages one instance's morph record.
///
/// `vertex_count` is the base vertex count; `targets` carries the per-vertex
/// deltas; `weights` the per-target weights. Top-[`MAX_ACTIVE_MORPHS`] active
/// targets by weight ([`select_active_morphs`]); `offset` is `base_offset` (the
/// current word length of the morph buffer before this record); nothing active
/// → [`MORPH_OFFSET_NONE`] and no words. Missing per-target delta entries read
/// as `0`.
///
/// `targets` indices that have no entry are dropped: the record's target list
/// must be dense. If every active index is out of range the result is
/// [`MORPH_OFFSET_NONE`] as well.
pub fn stage_morph(
    base_offset: u32,
    vertex_count: usize,
    targets: &[MorphTarget],
    weights: &[f32],
) -> StagedMorph {
    let active: Vec<(usize, f32)> = select_active_morphs(weights, MAX_ACTIVE_MORPHS)
        .into_iter()
        .filter(|(index, _)| targets.get(*index).is_some())
        .collect();
    if active.is_empty() {
        return StagedMorph {
            words: Vec::new(),
            offset: MORPH_OFFSET_NONE,
        };
    }
    let vertices = vertex_count as u32;
    let stride = MORPH_TARGET_HEADER_WORDS + MORPH_DELTA_WORDS_PER_VERTEX * vertices;
    let mut record = vec![0u32; MORPH_HEADER_WORDS as usize];
    record[MORPH_ACTIVE_COUNT_WORD as usize] = active.len() as u32;
    record[MORPH_VERTEX_COUNT_WORD as usize] = vertices;
    record.reserve((active.len() as u32 * stride) as usize);
    for (index, weight) in &active {
        let target = &targets[*index];
        record.push(weight.to_bits());
        push_deltas(&mut record, vertices, |v| {
            target
                .positions
                .get(v as usize)
                .copied()
                .unwrap_or(NO_DELTA)
        });
        push_deltas(&mut record, vertices, |v| {
            target
                .normals
                .as_ref()
                .and_then(|n| n.get(v as usize))
                .copied()
                .unwrap_or(NO_DELTA)
        });
        push_deltas(&mut record, vertices, |v| {
            target
                .tangents
                .as_ref()
                .and_then(|t| t.get(v as usize))
                .copied()
                .unwrap_or(NO_DELTA)
        });
    }
    StagedMorph {
        words: record,
        offset: base_offset,
    }
}

/// Appends `vertices` copies of one delta triple, one interleaved triple per
/// vertex — the layout the shader indexes with `slot * DELTA_LANES`.
fn push_deltas(record: &mut Vec<u32>, vertices: u32, delta: impl Fn(u32) -> [f32; 3]) {
    for vertex in 0..vertices {
        record.extend(delta(vertex).map(f32::to_bits));
    }
}

/// Dispatch params of the pre-pass (`@group(0) @binding(3)` uniform).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct MorphParams {
    /// Vertices to morph.
    pub vertex_count: u32,
    /// `morph_offset` word index into the morph buffer, or
    /// [`MORPH_OFFSET_NONE`].
    pub rec: u32,
    /// Row width in words: [`VERTEX_WORDS`] or [`SKINNED_VERTEX_WORDS`].
    pub words_per_vertex: u32,
    /// Padding to 16-byte uniform alignment.
    pub _pad: u32,
}

/// One entry's staged morph pre-pass: everything a draw needs to record it.
///
/// Owned by the renderer's per-entity buffer cache (`renderer::mesh_cache`) and
/// surfaced through [`crate::renderer::CustomGbufferDraw::morph`], so
/// [`Renderer3D::render_morph_prepass`](crate::renderer::Renderer3D::render_morph_prepass)
/// can record it without touching the cache again.
#[derive(Clone)]
pub struct MorphDraw {
    /// Base (bind-pose) rows the pre-pass reads.
    pub base: wgpu::Buffer,
    /// Staged record words (`STORAGE`).
    pub record: wgpu::Buffer,
    /// Dispatch params (`UNIFORM`).
    pub params: wgpu::Buffer,
    /// Morphed output rows — what the draw binds as the vertex buffer after
    /// the pre-pass has been recorded.
    pub out: wgpu::Buffer,
    /// Vertices to morph (the dispatch size).
    pub vertex_count: u32,
}

/// Buffers one pre-pass invocation reads and writes.
///
/// Grouped so the dispatch call stays inside the argument budget: base rows in,
/// morphed rows out, with the record and its params.
pub struct MorphBuffers<'a> {
    /// Bind-pose rows the pass reads.
    pub base: &'a wgpu::Buffer,
    /// Staged record words.
    pub record: &'a wgpu::Buffer,
    /// Dispatch params ([`MorphParams`]).
    pub params: &'a wgpu::Buffer,
    /// Morphed output rows the pass writes.
    pub out: &'a wgpu::Buffer,
}

/// Storage-buffer binding type of the pre-pass.
fn storage(read_only: bool) -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only },
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

/// Uniform-buffer binding type of the pre-pass params.
fn uniform() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

/// The morph compute pre-pass: pipeline plus layout.
///
/// One instance serves both row layouts, because the row width is a dispatch
/// parameter ([`MorphParams::words_per_vertex`]) rather than a shader constant:
/// a classic [`Vertex`] row is [`VERTEX_WORDS`] words and a `SkinnedVertex` row
/// [`SKINNED_VERTEX_WORDS`], and the shader copies whatever follows the morphed
/// prefix verbatim.
pub struct MorphCompute {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl MorphCompute {
    /// Builds the pipeline and bind-group layout (one call per device).
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("morph pre-pass"),
            source: wgpu::ShaderSource::Wgsl(wgsl_source().into()),
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("morph pre-pass layout"),
            entries: &[
                entry(BASE_BINDING, storage(true)),
                entry(RECORD_BINDING, storage(true)),
                entry(OUTPUT_BINDING, storage(false)),
                entry(PARAMS_BINDING, uniform()),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("morph pre-pass pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("morph pre-pass"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(MORPH_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        Self { pipeline, layout }
    }

    /// Allocates a morphed output buffer for `vertex_count` rows of `words`.
    ///
    /// `VERTEX` so a render pass can bind it, `STORAGE` for the compute write,
    /// `COPY_SRC` so a gate can read the result back.
    pub fn output_buffer(device: &wgpu::Device, vertex_count: u32, words: u32) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("morph output rows"),
            size: (vertex_count as u64) * (words as u64) * WORD_BYTES,
            usage: wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        })
    }

    /// Records the pre-pass: [`MorphBuffers`] in, morph out, `vertex_count`
    /// invocations.
    ///
    /// `base` and `record` are read, `out` is written and `params` is the
    /// uniform. Record it before the pass that draws `out`; a dispatch of zero
    /// vertices records nothing.
    pub fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        buffers: MorphBuffers<'_>,
        vertex_count: u32,
    ) {
        if vertex_count == 0 {
            return;
        }
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("morph pre-pass bind group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: BASE_BINDING,
                    resource: buffers.base.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: RECORD_BINDING,
                    resource: buffers.record.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: OUTPUT_BINDING,
                    resource: buffers.out.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: PARAMS_BINDING,
                    resource: buffers.params.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(vertex_count.div_ceil(WORKGROUP), 1, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(position: [f32; 3]) -> MorphTarget {
        MorphTarget::positions(vec![position])
    }

    #[test]
    fn row_widths_match_the_vertex_layouts() {
        // The pre-pass copies the row word by word, so the widths must track
        // the vertex structs: the classic row carries tangent and handedness,
        // the skinned one adds joints and weights.
        assert_eq!(
            VERTEX_WORDS as usize,
            std::mem::size_of::<crate::mesh::Vertex>() / std::mem::size_of::<f32>()
        );
        assert_eq!(
            SKINNED_VERTEX_WORDS as usize,
            std::mem::size_of::<crate::mesh::SkinnedVertex>() / std::mem::size_of::<f32>()
        );
    }

    #[test]
    fn inactive_record_is_none_and_empty() {
        let staged = stage_morph(0, 1, &[target([1.0, 0.0, 0.0])], &[0.0]);
        assert_eq!(staged.offset, MORPH_OFFSET_NONE);
        assert!(staged.words.is_empty());
    }

    #[test]
    fn top_n_by_weight_and_dense_layout() {
        let targets: Vec<MorphTarget> = (0..12)
            .map(|index| target([index as f32, 0.0, 0.0]))
            .collect();
        let weights: Vec<f32> = (0..12).map(|index| index as f32 / 100.0).collect();
        let staged = stage_morph(0, 1, &targets, &weights);
        assert_eq!(
            staged.words[MORPH_ACTIVE_COUNT_WORD as usize] as usize,
            MAX_ACTIVE_MORPHS
        );
        assert_eq!(staged.words[MORPH_VERTEX_COUNT_WORD as usize], 1);
        // Highest weight first: target 11 at 0.11.
        let first_weight = f32::from_bits(staged.words[MORPH_HEADER_WORDS as usize]);
        assert!((first_weight - 0.11).abs() < 1e-6);
        assert_eq!(
            staged.words.len(),
            MORPH_HEADER_WORDS as usize + MAX_ACTIVE_MORPHS * 10
        );
    }

    #[test]
    fn inactive_offset_skips_the_record_but_keeps_prior_words() {
        // Two instances: the first morphs, the second does not. The second's
        // offset is the sentinel, so the buffer holds only the first record.
        let first = stage_morph(0, 1, &[target([1.0, 0.0, 0.0])], &[1.0]);
        let second = stage_morph(
            first.words.len() as u32,
            1,
            &[target([1.0, 0.0, 0.0])],
            &[0.0],
        );
        assert_eq!(second.offset, MORPH_OFFSET_NONE);
        assert!(
            second.words.is_empty(),
            "an inactive record stages no words"
        );
        // A record is the header plus one target's weight and deltas.
        let expected =
            MORPH_HEADER_WORDS + MORPH_TARGET_HEADER_WORDS + MORPH_DELTA_WORDS_PER_VERTEX;
        assert_eq!(first.words.len(), expected as usize);
    }
}
