//! Vertex stage of the meshlet triangle stream (#235).
//!
//! The meshlet culling's triangle stream (`ornis-gpu-meshlet-cull::stream`)
//! keeps the triangles of the kept pairs — a listed instance and one of its
//! meshlets — that can produce a fragment, as one index stream drawn with a
//! single indexed indirect draw and no vertex buffer. Each index is
//! `pair · PAIR_VERTICES + corner`: the pair's slot in the stream's pairs
//! and the corner's vertex within the pair's meshlet. `vs_main_stream`
//! decodes it:
//!
//! 1. the pair's `PerObject` index and meshlet from the stream's pairs
//!    ([`PAIR_WORDS`] words per pair, the object first);
//! 2. the mesh vertex from the meshlets' topology: the meshlet's first
//!    vertex is word `meshlet · TOPOLOGY_WORDS`, and the vertex section
//!    starts at word [`VERTICES_AT_FIELD`] of the uniform;
//! 3. the vertex's row of [`VERTEX_WORDS`] `f32` words — the mesh's vertex
//!    buffer bound as storage, laid out as its vertex attributes —
//!    pulled instead of read from the vertex inputs,
//!
//! then shades it as `vs_main_indirect` does (the same varyings and clip
//! position, see [`crate::vertex`]), so the fragment stage is unchanged.
//!
//! # Bindings
//!
//! | group | binding | resource |
//! |---|---|---|
//! | 0 | 0, 1 | as `vs_main` (camera, `PerObject` records) |
//! | 1 | 0 | the stream's pairs |
//! | 1 | 1 | the meshlets' topology |
//! | 1 | 2 | the vertex rows, read as `f32` words |
//! | 1 | 3 | [`StreamVertices`] uniform |

// `ReadOnly` names the access mode `#[gpu_entry]` writes into the storage parameters.
use ornis_gpu_shader::{GpuStruct, ReadOnly, Storage, Uniform, gpu_entry, vertex_index};

use crate::layout::Camera;
use crate::vertex::{
    Attributes, HANDEDNESS_LOCATION, NORMAL_LOCATION, TANGENT_LOCATION, UV_OUT_LOCATION,
    shade_vertex,
};

/// Vertex slots of one pair in the stream's indices: a meshlet's most
/// vertices (`ornis-gpu-meshlet-cull`'s `MESHLET_VERTICES`).
pub const PAIR_VERTICES: u32 = 64;
/// Words of one stream pair: its `PerObject` index, then its meshlet.
pub const PAIR_WORDS: u32 = 2;
/// Topology words per meshlet: its first vertex, first triangle and
/// triangle count.
pub const TOPOLOGY_WORDS: u32 = 3;
/// Words of one vertex row (the host's `Vertex`, 52 bytes).
pub const VERTEX_WORDS: u32 = 13;
/// Row word of the object-space position.
pub const POSITION_WORD: u32 = 0;
/// Row word of the object-space normal.
pub const NORMAL_WORD: u32 = 3;
/// Row word of the texture coordinates.
pub const UV_WORD: u32 = 6;
/// Row word of the object-space tangent.
pub const TANGENT_WORD: u32 = 8;
/// Row word of the bitangent sign.
pub const HANDEDNESS_WORD: u32 = 11;
/// [`StreamVertices`] field of the topology's first meshlet vertex word.
pub const VERTICES_AT_FIELD: usize = 0;

/// The stream's vertex uniform: one `u32`, the word of the topology's
/// vertex section ([`VERTICES_AT_FIELD`]).
pub struct StreamVertices;

impl GpuStruct for StreamVertices {
    const ID: u32 = 2;
    const FIELD_TAGS: &'static [u8] = &[ornis_gpu_shader::TYPE_TAG_U32];
}

/// The row word of the attribute at vertex input `location`.
#[must_use]
pub const fn row_word(location: u32) -> u32 {
    match location {
        NORMAL_LOCATION => NORMAL_WORD,
        UV_OUT_LOCATION => UV_WORD,
        TANGENT_LOCATION => TANGENT_WORD,
        HANDEDNESS_LOCATION => HANDEDNESS_WORD,
        _ => POSITION_WORD,
    }
}

/// A vertex row pulled from storage: the attributes at word `row` of
/// `rows`.
struct Pulled<'a> {
    /// The vertex rows.
    rows: &'a Storage<f32, 1, 2>,
    /// The row's first word.
    row: u32,
}

impl Attributes for Pulled<'_> {
    // qual:allow(test_quality, untested) reason: "reads a GPU binding; the meshlet stream pixel gate (`meshlet_draw_gpu`) draws it"
    #[inline(always)]
    fn lane<const LOC: u32, const LANES: u32, const LANE: u32>(&self) -> f32 {
        self.rows.load(self.row + row_word(LOC) + LANE)
    }
}

/// G-buffer vertex stage of the meshlet triangle stream: the vertex of
/// stream index `vertex_index` pulled from the vertex rows, then the
/// shared transform (see the module docs).
#[gpu_entry(vertex)]
// qual:api — wasm export declared by `#[gpu_entry]`; rustqual reads the source
// attribute, not the macro's `#[unsafe(export_name = "vs_main_stream")]`.
pub fn vs_main_stream(
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<u32>,
    #[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera>,
    #[gpu(storage_buffer, group = 1, binding = 0, read_only)] pairs: Storage<u32>,
    #[gpu(storage_buffer, group = 1, binding = 1, read_only)] topology: Storage<u32>,
    #[gpu(storage_buffer, group = 1, binding = 2, read_only)] rows: Storage<f32>,
    #[gpu(uniform, group = 1, binding = 3)] stream: Uniform<StreamVertices>,
) {
    let vertices_at = stream.field_u32::<VERTICES_AT_FIELD>();
    let index = vertex_index();
    let pair = index / PAIR_VERTICES;
    let corner = index % PAIR_VERTICES;
    let object = pairs.load(pair * PAIR_WORDS);
    let meshlet = pairs.load(pair * PAIR_WORDS + 1);
    let first_vertex = topology.load(meshlet * TOPOLOGY_WORDS);
    let vertex = topology.load(vertices_at + first_vertex + corner);
    let pulled = Pulled {
        rows: &rows,
        row: vertex * VERTEX_WORDS,
    };
    shade_vertex(object, &camera, &objects, &pulled);
}

#[cfg(test)]
mod tests {
    use super::{
        HANDEDNESS_WORD, NORMAL_WORD, POSITION_WORD, TANGENT_WORD, UV_WORD, VERTEX_WORDS, row_word,
    };
    use crate::vertex::{
        HANDEDNESS_LOCATION, NORMAL_LOCATION, POSITION_LOCATION, TANGENT_LOCATION, UV_OUT_LOCATION,
    };

    #[test]
    fn every_input_location_maps_to_its_row_word() {
        let words = [
            POSITION_LOCATION,
            NORMAL_LOCATION,
            UV_OUT_LOCATION,
            TANGENT_LOCATION,
            HANDEDNESS_LOCATION,
        ]
        .map(row_word);
        assert_eq!(
            words,
            [
                POSITION_WORD,
                NORMAL_WORD,
                UV_WORD,
                TANGENT_WORD,
                HANDEDNESS_WORD
            ]
        );
        // The handedness pair closes the row.
        assert_eq!(HANDEDNESS_WORD + 2, VERTEX_WORDS);
    }
}
