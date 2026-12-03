//! Morph targets ("blend shapes") on the GPU render path (issue #153).
//!
//! The CPU reference is [`ornis_animation::apply_morphs`]; this module
//! stages morph data for upload and defines the GPU layout, keeping the
//! two paths at parity. **Application order: morphs before skinning** —
//! morph the bind pose, then apply linear-blend skinning, matching
//! [`ornis_animation::skin_vertices`] fed with morphed inputs.
//!
//! # GPU application: compute pre-pass (chosen over in-vertex-stage)
//!
//! Morph deltas are per *vertex-slot*; the classic and skinned vertex
//! stages read vertices through an index buffer, and WGSL exposes
//! `@builtin(vertex_index)` (the *indexed* value), not the raw vertex
//! slot. A **compute pre-pass** over the raw arrays has no such ambiguity:
//! one invocation per (instance, vertex) reads base + deltas + per-instance
//! weights and writes morphed `Vertex`/`SkinnedVertex` rows; classic,
//! skinned and shadow pipelines then read the output vertex buffer
//! unchanged. A `weights == 0` instance produces output **bit-for-bit**
//! identical to the base (no morph binding needed) — matching
//! [`ornis_animation::apply_morphs`]. Normals are renormalized after
//! morphing. This is the design; see [`morph_storage_bytes`] for layout.
//!
//! # Wasm / WebGPU limits
//!
//! `maxStorageBuffersPerShaderStage` is `8` in `wgpu::Limits::default()`
//! (WebGPU downlevel). Morph uses **one** extra storage binding; skinned
//! already uses three (`objects`, `palette`, `previous_palette`) + one
//! fragment `materials`. We therefore keep the whole morph payload in a
//! **single** storage buffer, cap active targets at
//! [`MAX_ACTIVE_MORPHS`], and stage dense f32. On WebGPU/wasm no new
//! limit is required.
//!
//! # Layout (single `morph` storage buffer, f32/u32 words)
//!
//! Per-instance record, selected **top-N by weight** via
//! [`select_active_morphs`], `N ≤ [`MAX_ACTIVE_MORPHS`]`. Deltas are
//! stored **SoA per target**, dense. See [`morph_storage_bytes`].

pub use ornis_animation::MAX_ACTIVE_MORPHS;
pub use ornis_animation::MorphTarget;
pub use ornis_animation::apply_morphs;
pub use ornis_animation::select_active_morphs;

/// Word index inside a per-instance record of `active_count`.
pub const MORPH_ACTIVE_COUNT_WORD: u32 = 0;
/// Word index inside a per-instance record of `vertex_count`.
pub const MORPH_VERTEX_COUNT_WORD: u32 = 1;
/// Header words before the active-target list.
pub const MORPH_HEADER_WORDS: u32 = 4;
/// Words per active target: `weight`, then `vertex_count·9` delta words
/// (POSITION×3, NORMAL×3, TANGENT×3, dense SoA per target).
pub const MORPH_TARGET_HEADER_WORDS: u32 = 1;
/// Scalar words per vertex across position+normal+tangent deltas.
pub const MORPH_DELTA_WORDS_PER_VERTEX: u32 = 9;

/// Sentinel `morph_offset` meaning "no morph for this instance".
pub const MORPH_OFFSET_NONE: u32 = u32::MAX;

/// One staged per-instance morph record packed for upload.
#[derive(Debug, Clone, PartialEq)]
pub struct StagedMorph {
    /// Flat f32 words appended to the `morph` storage buffer.
    pub words: Vec<f32>,
    /// Word offset (`morph_offset`) into `morph_storage`, or
    /// [`MORPH_OFFSET_NONE`] when nothing active.
    pub offset: u32,
}

/// Stages one instance's morph record.
///
/// `base_positions`/`base_normals`/`base_tangents` lengths are the base
/// vertex count; `targets` per-vertex deltas; `weights` per-target.
/// Top-[`MAX_ACTIVE_MORPHS`] active targets by weight
/// ([`select_active_morphs`]); `offset` is `base_offset` (current length of
/// the morph buffer before this record); nothing active →
/// [`MORPH_OFFSET_NONE`]. Missing per-target delta entries read as `0`.
pub fn stage_morph(
    base_offset: u32,
    vertex_count: usize,
    targets: &[MorphTarget],
    weights: &[f32],
) -> StagedMorph {
    let active = select_active_morphs(weights, MAX_ACTIVE_MORPHS);
    let active: Vec<(usize, f32)> = active
        .into_iter()
        .filter(|(index, _)| targets.get(*index).is_some())
        .collect();
    if active.is_empty() {
        return StagedMorph {
            words: Vec::new(),
            offset: MORPH_OFFSET_NONE,
        };
    }
    let v = vertex_count;
    let stride = MORPH_TARGET_HEADER_WORDS + MORPH_DELTA_WORDS_PER_VERTEX * v as u32;
    let mut words = vec![0.0f32; MORPH_HEADER_WORDS as usize];
    words[MORPH_ACTIVE_COUNT_WORD as usize] = active.len() as f32;
    words[MORPH_VERTEX_COUNT_WORD as usize] = v as f32;
    // header total + active list
    let mut record = words;
    record.reserve((MORPH_HEADER_WORDS + active.len() as u32 * stride) as usize);
    for (index, weight) in &active {
        let target = &targets[*index];
        record.push(*weight);
        // POSITION deltas (dense SoA per target)
        for vert in 0..v {
            let d = target.positions.get(vert).copied().unwrap_or([0.0; 3]);
            record.push(d[0]);
            record.push(d[1]);
            record.push(d[2]);
        }
        // NORMAL deltas
        for vert in 0..v {
            let d = target
                .normals
                .as_ref()
                .and_then(|n| n.get(vert))
                .copied()
                .unwrap_or([0.0; 3]);
            record.push(d[0]);
            record.push(d[1]);
            record.push(d[2]);
        }
        // TANGENT deltas
        for vert in 0..v {
            let d = target
                .tangents
                .as_ref()
                .and_then(|t| t.get(vert))
                .copied()
                .unwrap_or([0.0; 3]);
            record.push(d[0]);
            record.push(d[1]);
            record.push(d[2]);
        }
    }
    StagedMorph {
        words: record,
        offset: base_offset,
    }
}

/// Bytemuck-castable upload bytes for a combined `morph` storage buffer.
///
/// `records` are appended in staging order; `morph_offset` per instance
/// indexes words. Empty when no instance morphs.
pub fn morph_storage_bytes(records: &[StagedMorph]) -> Vec<u8> {
    let mut words: Vec<f32> = Vec::new();
    for rec in records {
        words.extend_from_slice(&rec.words);
    }
    bytemuck::cast_slice(&words).to_vec()
}

/// CPU reference re-export: positions+normals after morphing.
pub fn apply_morphs_cpu(
    base_positions: &[[f32; 3]],
    base_normals: &[[f32; 3]],
    targets: &[MorphTarget],
    weights: &[f32],
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    apply_morphs(base_positions, base_normals, targets, weights)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(p: [f32; 3]) -> MorphTarget {
        MorphTarget::positions(vec![p])
    }

    #[test]
    fn no_active_yields_none_offset() {
        let s = stage_morph(0, 1, &[target([1.0, 0.0, 0.0])], &[0.0]);
        assert_eq!(s.offset, MORPH_OFFSET_NONE);
        assert!(s.words.is_empty());
    }

    #[test]
    fn top_n_by_weight_and_dense_layout() {
        let targets: Vec<MorphTarget> = (0..12).map(|i| target([i as f32, 0.0, 0.0])).collect();
        let weights: Vec<f32> = (0..12).map(|i| i as f32 / 100.0).collect();
        let s = stage_morph(0, 1, &targets, &weights);
        // active_count word
        assert_eq!(
            s.words[MORPH_ACTIVE_COUNT_WORD as usize] as usize,
            MAX_ACTIVE_MORPHS
        );
        assert_eq!(s.words[MORPH_VERTEX_COUNT_WORD as usize] as usize, 1);
        // top-8 are indices 11..=4 (weights descending)
        let first_weight = s.words[MORPH_HEADER_WORDS as usize];
        assert!((first_weight - 0.11).abs() < 1e-6);
    }
}
