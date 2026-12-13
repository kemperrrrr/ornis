//! The topology's layout, and its constants against the kernel's.

use ornis_assets::meshlets::{MAX_MESHLET_TRIANGLES, MAX_MESHLET_VERTICES, MeshletSet};
use ornis_gpu_meshlet_cull::{WORKGROUP, stream as kernel};

use super::{CORNER_BITS, CORNERS, TOPOLOGY_WORDS, meshlet_topology};
use crate::mesh::sphere_soup;

/// A two-level sphere's meshlets.
fn sphere_set() -> MeshletSet {
    let mut set = MeshletSet::default();
    let mut base = 0;
    for (sectors, stacks) in [(16, 12), (8, 6)] {
        let (positions, indices) = sphere_soup(1.0, sectors, stacks);
        set.push_level(&positions, &indices, base);
        base += u32::try_from(positions.len()).expect("small sphere");
    }
    set
}

#[test]
fn every_corner_decodes_to_the_meshlet_index() {
    let set = sphere_set();
    let topology = meshlet_topology(&set).expect("small set");
    let words = &topology.words;
    let indices = crate::meshlet_cull::meshlet_indices(&set);
    let mut decoded = Vec::new();
    for meshlet in 0..set.meshlets.len() {
        let info = &words[meshlet * TOPOLOGY_WORDS..][..TOPOLOGY_WORDS];
        let (first_vertex, first_triangle, count) = (info[0], info[1], info[2]);
        for triangle in 0..count {
            let word = words[(topology.triangles_at + first_triangle + triangle) as usize];
            for corner in 0..CORNERS as u32 {
                let local = (word >> (corner * CORNER_BITS)) & ((1 << CORNER_BITS) - 1);
                let at = topology.vertices_at + first_vertex + local;
                decoded.push(words[at as usize]);
            }
        }
    }
    assert_eq!(decoded, indices);
    assert_eq!(
        words.len(),
        set.meshlets.len() * TOPOLOGY_WORDS + set.triangles.len() + set.vertices.len()
    );
    // The kernel decodes the same layout.
    assert_eq!(TOPOLOGY_WORDS, kernel::TOPOLOGY_WORDS as usize);
    assert_eq!(CORNER_BITS, kernel::CORNER_BITS);
    assert_eq!(MAX_MESHLET_VERTICES, kernel::MESHLET_VERTICES as usize);
    // One invocation per triangle slot of a pair.
    const { assert!(MAX_MESHLET_TRIANGLES <= WORKGROUP as usize) };
}

#[test]
fn a_meshlet_the_stream_cannot_cull_has_no_topology() {
    let set = sphere_set();
    assert!(meshlet_topology(&set).is_some());
    let breaks: [fn(&mut MeshletSet); 4] = [
        // A corner past the meshlet's vertices.
        |set| set.triangles[0][1] = u8::try_from(set.meshlets[0].vertex_count).expect("small"),
        // More triangles than one workgroup.
        |set| set.meshlets[0].triangle_count = MAX_MESHLET_TRIANGLES as u32 + 1,
        // More vertices than a pair's slot.
        |set| set.meshlets[0].vertex_count = MAX_MESHLET_VERTICES as u32 + 1,
        // A range past the set.
        |set| set.meshlets[0].vertex_offset = u32::try_from(set.vertices.len()).expect("small"),
    ];
    for (case, broken) in breaks.into_iter().enumerate() {
        let mut set = set.clone();
        broken(&mut set);
        assert!(meshlet_topology(&set).is_none(), "case {case}");
    }
}
