//! Meshlet vertex stage (#235, stage 2b): vertex pulling for the indexed
//! draw the meshlet culling (`ornis-gpu-meshlet-cull`) compacts.
//!
//! Each kept pair of an instance and a meshlet owns one output slot, and
//! its index block numbers the meshlet's corners `slot · SLOT_VERTICES +
//! local`. `vs_main_meshlet` splits `vertex_index` back into the slot and
//! the meshlet-local vertex, reads the slot record (the instance's
//! `PerObject` index and the meshlet's index), looks the local vertex up in
//! the meshlet's vertex list, and pulls that vertex out of the mesh's
//! vertex buffer bound as storage — then transforms it exactly like
//! `vs_main` (the shared `shade_vertex`).
//!
//! # Bindings (group 1)
//!
//! | binding | resource |
//! |---|---|
//! | 1 | the culling output: [`SLOT_WORDS`] words per slot record first |
//! | 2 | meshlet words: [`META_WORDS`] per meshlet, then the packed triangles and the vertex indices |
//! | 3 | the mesh's interleaved vertices, [`VERTEX_FLOATS`] `f32`s each |
//!
//! Binding 0 of group 1 stays the indirect entry's visibility list.

use crate::layout::Camera;
use crate::vertex::{Attributes, shade_vertex};
use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::Uniform;
use ornis_gpu_shader::gpu_entry;
use ornis_gpu_shader::vertex_index;

/// Vertex numbers one output slot owns (the culling kernel's
/// `MAX_VERTICES`): index `i` belongs to slot `i / SLOT_VERTICES`.
pub const SLOT_VERTICES: u32 = 64;
/// Words of one slot record: the `PerObject` index, then the meshlet.
pub const SLOT_WORDS: u32 = 2;
/// Words of one meshlet's record at the front of the meshlet words.
pub const META_WORDS: u32 = 4;
/// Word of a meshlet record holding the first word of its vertex indices.
pub const VERTEX_WORD: u32 = 0;
/// `f32`s of one interleaved vertex: position, normal, uv, tangent and
/// handedness.
pub const VERTEX_FLOATS: u32 = 13;
/// First float of the normal in a vertex.
pub const NORMAL_FLOAT: u32 = 3;
/// First float of the uv in a vertex.
pub const UV_FLOAT: u32 = 6;
/// First float of the tangent in a vertex.
pub const TANGENT_FLOAT: u32 = 8;
/// First float of the handedness in a vertex.
pub const HANDEDNESS_FLOAT: u32 = 11;

/// Group of the pulled vertices.
const VERTICES_GROUP: u32 = 1;
/// Binding of the pulled vertices.
const VERTICES_BINDING: u32 = 3;
/// The pulled vertices as the entry binds them.
type Vertices = Storage<f32, VERTICES_GROUP, VERTICES_BINDING>;

/// Three consecutive floats of `vertices` from `at`.
#[inline(always)]
fn triple(vertices: &Vertices, at: u32) -> (f32, f32, f32) {
    (
        vertices.load(at),
        vertices.load(at + 1),
        vertices.load(at + 2),
    )
}

/// Two consecutive floats of `vertices` from `at`.
#[inline(always)]
fn pair(vertices: &Vertices, at: u32) -> (f32, f32) {
    (vertices.load(at), vertices.load(at + 1))
}

/// The attributes of vertex `vertex` of the interleaved `vertices`.
#[inline(always)]
fn pulled_attributes(vertices: &Vertices, vertex: u32) -> Attributes {
    let base = vertex * VERTEX_FLOATS;
    Attributes {
        position: triple(vertices, base),
        normal: triple(vertices, base + NORMAL_FLOAT),
        uv: pair(vertices, base + UV_FLOAT),
        tangent: triple(vertices, base + TANGENT_FLOAT),
        handedness: pair(vertices, base + HANDEDNESS_FLOAT),
    }
}

/// G-buffer meshlet vertex stage: the slot record of `vertex_index` picks
/// the object record and the meshlet, the meshlet's vertex list the mesh
/// vertex, which is pulled from storage before the shared transform.
#[gpu_entry(vertex)]
pub fn vs_main_meshlet(
    #[gpu(storage_buffer, group = 0, binding = 1, read_only)] objects: Storage<u32>,
    #[gpu(uniform, group = 0, binding = 0)] camera: Uniform<Camera>,
    #[gpu(storage_buffer, group = 1, binding = 1, read_only)] slots: Storage<u32>,
    #[gpu(storage_buffer, group = 1, binding = 2, read_only)] meshlets: Storage<u32>,
    #[gpu(storage_buffer, group = 1, binding = 3, read_only)] vertices: Storage<f32>,
) {
    let number = vertex_index();
    let slot = number / SLOT_VERTICES;
    let local = number - slot * SLOT_VERTICES;
    let object = slots.load(slot * SLOT_WORDS);
    let meshlet = slots.load(slot * SLOT_WORDS + 1);
    let first = meshlets.load(meshlet * META_WORDS + VERTEX_WORD);
    let vertex = meshlets.load(first + local);
    let at = pulled_attributes(&vertices, vertex);
    shade_vertex(object, &camera, &objects, &at);
}

#[cfg(test)]
mod tests {
    use ornis_gpu_meshlet_cull as kernel;

    // The entry reads the slot records and the meshlet words the culling
    // kernel writes.
    const _: () = {
        assert!(super::SLOT_VERTICES == kernel::MAX_VERTICES);
        assert!(super::SLOT_WORDS == kernel::SLOT_WORDS);
        assert!(super::META_WORDS == kernel::META_WORDS);
        assert!(super::VERTEX_WORD == kernel::VERTEX_WORD);
    };
}
