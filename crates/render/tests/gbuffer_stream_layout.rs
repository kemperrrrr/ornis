//! The meshlet triangle stream's vertex entry (`ornis-gpu-gbuffer`'s
//! `vs_main_stream`, #235) pulls the mesh's vertex rows and decodes the
//! stream indices the meshlet culling writes; it hard-codes both layouts,
//! which this gate pins to their owners:
//!
//! * every attribute of [`Vertex::desc`] (the vertex buffer the stream binds
//!   as storage) at the row word the entry reads for its location, and the
//!   row of the entry's width;
//! * the index encoding and the pair and topology words of
//!   `ornis-gpu-meshlet-cull`'s stream.
//!
//! A separate test binary: `ornis-gpu-gbuffer` and `ornis-gpu-pbr` (linked
//! by the library's tests) export the same fragment entry names.

use ornis_gpu_gbuffer::stream as kernel;
use ornis_gpu_meshlet_cull::stream as culling;
use ornis_render::Vertex;

#[test]
fn the_stream_entry_pulls_the_vertex_layout_the_culling_writes_for() {
    let layout = Vertex::desc();
    let word = |bytes: u64| bytes / size_of::<f32>() as u64;
    assert_eq!(word(layout.array_stride), u64::from(kernel::VERTEX_WORDS));
    for attribute in layout.attributes {
        let location = attribute.shader_location;
        let pulled = kernel::row_word(location);
        assert_eq!(
            u64::from(pulled),
            word(attribute.offset),
            "location {location}"
        );
    }
    assert_eq!(kernel::PAIR_VERTICES, culling::MESHLET_VERTICES);
    assert_eq!(kernel::PAIR_WORDS, culling::PAIR_WORDS);
    assert_eq!(kernel::TOPOLOGY_WORDS, culling::TOPOLOGY_WORDS);
}
