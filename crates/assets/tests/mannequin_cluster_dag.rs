//! Real-asset CPU smoke test for the cluster DAG (#385).
//!
//! The starter mannequin is skinned. This test deliberately uses its raw
//! glTF vertex positions as static geometry; it does not apply the rest
//! pose or animate the skeleton. The skinning lanes join the build (the
//! dominant-joint boundary locks of `DagSkin`), but selection stays
//! bind-pose: no posed bound is claimed.
//! Each material primitive gets its own DAG, as in the current API.
//!
//! Run with `cargo test --release -p ornis-assets --test mannequin_cluster_dag -- --nocapture`.

#![cfg(feature = "gltf")]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use ornis_assets::cluster_dag::{ClusterDag, DagAttributes, DagSkin, DagView};
use ornis_assets::mesh_lod::generate_lod_chain;
use ornis_gltf::LoadedMesh;

type Boundary = BTreeMap<([u32; 3], [u32; 3]), i64>;

/// Canonical cyclic rotation preserves winding while ignoring the vertex
/// chosen as the start of a triangle.
fn oriented_triangle([a, b, c]: [u32; 3]) -> [u32; 3] {
    [[a, b, c], [b, c, a], [c, a, b]]
        .into_iter()
        .min()
        .expect("three rotations")
}

/// Signed unmatched directed edges by exact source position. Opposite edges
/// cancel even when a UV seam has distinct indices at the same position.
/// This checks topology, not visual quality or self-intersections.
fn boundary_edges(
    positions: &[[f32; 3]],
    triangles: impl IntoIterator<Item = [u32; 3]>,
) -> Boundary {
    let point = |index: u32| {
        positions[index as usize].map(|value| if value == 0.0 { 0 } else { value.to_bits() })
    };
    let mut edges = BTreeMap::new();
    for [a, b, c] in triangles {
        let (a, b, c) = (point(a), point(b), point(c));
        for (from, to) in [(a, b), (b, c), (c, a)] {
            if from < to {
                *edges.entry((from, to)).or_insert(0) += 1;
            } else if from > to {
                *edges.entry((to, from)).or_insert(0) -= 1;
            }
        }
    }
    edges.retain(|_, count| *count != 0);
    edges
}

/// The finest meshlets reproduce the source geometry and winding exactly.
fn source_triangles(mesh: &LoadedMesh, dag: &ClusterDag, primitive: usize) -> Vec<[u32; 3]> {
    let clusters = dag.clusters();
    let mut source: Vec<_> = mesh
        .indices
        .chunks_exact(3)
        .filter_map(|c| {
            (c[0] != c[1] && c[1] != c[2] && c[0] != c[2])
                .then_some(oriented_triangle([c[0], c[1], c[2]]))
        })
        .collect();
    let mut finest: Vec<_> = clusters
        .level(0)
        .expect("finest level")
        .iter()
        .flat_map(|meshlet| clusters.corners(meshlet))
        .map(oriented_triangle)
        .collect();
    source.sort_unstable();
    finest.sort_unstable();
    assert_eq!(finest, source, "primitive {primitive}: finest geometry");
    source
}

/// The center and largest extent of the raw positions, in object space.
fn center_extent(positions: &[[f32; 3]]) -> ([f32; 3], f32) {
    let mut minimum = [f32::INFINITY; 3];
    let mut maximum = [f32::NEG_INFINITY; 3];
    for point in positions {
        for lane in 0..3 {
            minimum[lane] = minimum[lane].min(point[lane]);
            maximum[lane] = maximum[lane].max(point[lane]);
        }
    }
    let center = std::array::from_fn(|lane| (minimum[lane] + maximum[lane]) * 0.5);
    let extent = (0..3)
        .map(|lane| maximum[lane] - minimum[lane])
        .fold(0.0_f32, f32::max);
    assert!(extent.is_finite() && extent > 0.0);
    (center, extent)
}

/// Flat and hierarchy selections agree, and preserve the source boundary.
fn check_cuts(mesh: &LoadedMesh, dag: &ClusterDag, primitive: usize, boundary: &Boundary) {
    let clusters = dag.clusters();
    let (center, extent) = center_extent(&mesh.positions);
    // A fixed perspective scale, with eyes expressed in raw object
    // coordinates: this does not model the glTF node's or skeleton's pose.
    for distance in [1.5_f32, 3.0, 8.0, 20.0, 100.0] {
        let view = DagView {
            eye: [center[0], center[1], center[2] + extent * distance],
            pixels_per_unit: 1303.7,
            threshold: 1.0,
        };
        let selected = dag.select(&view);
        let walked = dag.walk(&view);
        assert!(
            !selected.is_empty(),
            "primitive {primitive}, distance {distance}"
        );
        assert_eq!(
            walked.clusters, selected,
            "primitive {primitive}, distance {distance}"
        );
        let cut: Vec<_> = selected
            .iter()
            .flat_map(|&index| clusters.corners(&clusters.meshlets[index as usize]))
            .collect();
        assert!(!cut.is_empty());
        assert_eq!(
            &boundary_edges(&mesh.positions, cut.iter().copied()),
            boundary,
            "primitive {primitive}, distance {distance}: boundary changed"
        );
        eprintln!(
            "mannequin raw primitive={primitive} distance_extents={distance} selected_clusters={} selected_triangles={} walk_nodes={} walk_tested={}",
            selected.len(),
            cut.len(),
            walked.nodes,
            walked.tested,
        );
    }
}

/// Builds and checks a separate DAG for one material primitive.
fn check_primitive(mesh: &LoadedMesh, primitive: usize) -> Boundary {
    assert!(mesh.joints.is_some() && mesh.weights.is_some());
    assert!(!mesh.positions.is_empty() && !mesh.indices.is_empty());
    assert_eq!(mesh.indices.len() % 3, 0);
    let attributes = DagAttributes {
        normals: mesh.normals.as_deref(),
        uvs: mesh.uvs.as_deref(),
        skin: Some(DagSkin {
            joints: mesh.joints.as_deref().expect("checked above"),
            weights: mesh.weights.as_deref().expect("checked above"),
        }),
    };
    let start = Instant::now();
    let dag = ClusterDag::build_with_attributes(&mesh.positions, &mesh.indices, &attributes);
    let build_time = start.elapsed();
    let clusters = dag.clusters();
    assert!(!dag.lods().is_empty(), "primitive {primitive}: empty DAG");
    assert_eq!(clusters.meshlets.len(), dag.lods().len());
    let source = source_triangles(mesh, &dag, primitive);
    let boundary = boundary_edges(&mesh.positions, source.iter().copied());

    // Diagnostic only: the production skinned path does not use this chain.
    let start = Instant::now();
    let lod = generate_lod_chain(&mesh.positions, &mesh.indices);
    let lod_time = start.elapsed();
    let lod_triangles: Vec<_> = (0..lod.levels.len())
        .map(|level| lod.level(level).expect("existing level").len() / 3)
        .collect();
    eprintln!(
        "mannequin raw primitive={primitive} vertices={} source_triangles={} dag_clusters={} dag_levels={} dag_build_ms={:.3} static_lod_triangles={lod_triangles:?} static_lod_build_ms={:.3}",
        mesh.positions.len(),
        source.len(),
        clusters.meshlets.len(),
        clusters.levels.len(),
        build_time.as_secs_f64() * 1000.0,
        lod_time.as_secs_f64() * 1000.0,
    );
    check_cuts(mesh, &dag, primitive, &boundary);
    boundary
}

#[test]
fn mannequin_raw_primitives_build_and_select_consistent_dag_cuts() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let model = ornis_gltf::load_path(&path).expect("load starter mannequin");
    assert_eq!(model.primitives.len(), 2, "two material primitives");
    assert!(!model.skins.is_empty(), "the source is a skinned model");
    assert_eq!(
        model.primitives[0].node, model.primitives[1].node,
        "same object space"
    );
    let boundaries: Vec<_> = model
        .primitives
        .iter()
        .enumerate()
        .map(|(index, primitive)| check_primitive(&primitive.mesh, index))
        .collect();
    // Every sampled cut preserves each source boundary. The two source
    // boundaries match with opposite winding, so any sampled cuts join.
    assert!(!boundaries[0].is_empty(), "the fixture has a material seam");
    assert_eq!(boundaries[0].len(), boundaries[1].len());
    for (edge, count) in &boundaries[0] {
        assert_eq!(
            boundaries[1].get(edge),
            Some(&-count),
            "material seam {edge:?}"
        );
    }
}
