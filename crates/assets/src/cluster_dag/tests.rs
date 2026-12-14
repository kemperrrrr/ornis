use std::collections::BTreeMap;

use super::*;

/// Quads along each edge of a cube face of the test sphere.
const CELLS: u32 = 16;
/// Pixels per object unit at distance one of the test views.
const PIXELS: f32 = 800.0;
/// Pixels per unit no simplification error passes unseen.
const SHARP: f32 = 1.0e12;
/// Pixels per unit every simplification error passes unseen.
const BLURRED: f32 = 1.0e-12;
/// Eye distances of the test views, from inside the coarse spheres out.
const DISTANCES: [f32; 8] = [1.5, 3.0, 6.0, 12.0, 24.0, 48.0, 96.0, 192.0];
/// Direction of the test eyes (not along an axis or a cube diagonal).
const DIRECTION: [f32; 3] = [0.48, 0.6, 0.64];
/// Slack of the sphere containment check, relative to the parent radius.
const SLACK: f32 = 1.0e-5;
/// Corners in one triangle.
const CORNERS: usize = 3;
/// Source triangles per root triangle at least.
const REDUCTION: usize = 4;
/// Normal, then the two tangents (their cross product the normal), of each
/// cube face: every face's triangles wind counter-clockwise outwards.
const FACES: [[[f32; 3]; 3]; 6] = [
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    [[-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
    [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
    [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
    [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
];

/// A cube of `cells` × `cells` quads per face projected on the unit
/// sphere: closed, each face its own vertices (a seam along every cube
/// edge, the positions there bit-identical across faces).
fn cube_sphere(cells: u32) -> (Vec<[f32; 3]>, Vec<u32>) {
    let row = cells + 1;
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for [normal, u, v] in FACES {
        let base = positions.len() as u32;
        for j in 0..row {
            for i in 0..row {
                let (a, b) = (lane(i, cells), lane(j, cells));
                let point: [f32; 3] =
                    std::array::from_fn(|axis| normal[axis] + a * u[axis] + b * v[axis]);
                let length = point.iter().map(|x| x * x).sum::<f32>().sqrt();
                positions.push(point.map(|x| x / length));
            }
        }
        for j in 0..cells {
            for i in 0..cells {
                let corner = base + j * row + i;
                indices.extend([corner, corner + 1, corner + row + 1]);
                indices.extend([corner, corner + row + 1, corner + row]);
            }
        }
    }
    (positions, indices)
}

/// Grid line `index` of `cells` on a cube face, in `[-1, 1]`.
fn lane(index: u32, cells: u32) -> f32 {
    2.0 * index as f32 / cells as f32 - 1.0
}

/// Directed edges (by welded position) of `triangles` without exactly one
/// copy and exactly one reverse copy: `0` for a closed, consistently
/// wound surface without cracks or overlaps.
fn unmatched_edges(weld: &[u32], triangles: &[[u32; 3]]) -> usize {
    let mut edges: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for triangle in triangles {
        let welded = triangle.map(|vertex| weld[vertex as usize]);
        for (from, to) in [(0, 1), (1, 2), (2, 0)] {
            *edges.entry((welded[from], welded[to])).or_default() += 1;
        }
    }
    edges
        .iter()
        .filter(|&(&(a, b), &count)| count != 1 || edges.get(&(b, a)) != Some(&1))
        .count()
}

/// The triangles of `clusters`.
fn triangles(dag: &ClusterDag, clusters: &[u32]) -> Vec<[u32; 3]> {
    let set = &dag.clusters;
    let meshlets = clusters
        .iter()
        .map(|&cluster| &set.meshlets[cluster as usize]);
    meshlets.flat_map(|meshlet| set.corners(meshlet)).collect()
}

/// The roots: the clusters no group simplified.
fn roots(dag: &ClusterDag) -> Vec<u32> {
    let clusters = 0..dag.lods.len() as u32;
    let root = |cluster: &u32| dag.lods[*cluster as usize].parent.error.is_infinite();
    clusters.filter(root).collect()
}

/// The level of each cluster.
fn levels(dag: &ClusterDag) -> Vec<usize> {
    let mut level_of = vec![0; dag.lods.len()];
    for (level, range) in dag.clusters.levels.iter().enumerate() {
        for cluster in range.clone() {
            level_of[cluster as usize] = level;
        }
    }
    level_of
}

/// The test view at `distance` along [`DIRECTION`] with `pixels`.
fn view(distance: f32, pixels: f32) -> DagView {
    DagView {
        eye: DIRECTION.map(|lane| lane * distance),
        pixels_per_unit: pixels,
        threshold: 1.0,
    }
}

#[test]
fn level_zero_covers_the_mesh_and_every_level_indexes_the_source() {
    let (positions, indices) = cube_sphere(CELLS);
    let dag = ClusterDag::build(&positions, &indices);
    let leaves: Vec<u32> = dag.level(0).expect("level 0").collect();
    assert_eq!(triangles(&dag, &leaves).len(), indices.len() / CORNERS);
    assert!(dag.clusters.levels.len() > 2, "{:?}", dag.clusters.levels);
    assert_eq!(dag.lods.len(), dag.clusters.meshlets.len());
    let count = positions.len() as u32;
    assert!(dag.clusters.vertices.iter().all(|&vertex| vertex < count));
    let coarse = triangles(&dag, &roots(&dag)).len();
    assert!(
        coarse > 0 && coarse * REDUCTION < indices.len() / CORNERS,
        "{coarse} root triangles"
    );
    assert!(dag.clusters.levels.len() <= MAX_DAG_LEVELS);
}

#[test]
fn errors_and_spheres_grow_towards_the_roots() {
    let (positions, indices) = cube_sphere(CELLS);
    let dag = ClusterDag::build(&positions, &indices);
    for (cluster, lod) in dag.lods.iter().enumerate() {
        let (own, parent) = (lod.own, lod.parent);
        assert!(parent.error >= own.error, "{cluster}: {lod:?}");
        let offset: [f32; 3] = std::array::from_fn(|lane| parent.center[lane] - own.center[lane]);
        let distance = offset.iter().map(|lane| lane * lane).sum::<f32>().sqrt();
        let reach = distance + own.radius;
        assert!(
            reach <= parent.radius * (1.0 + SLACK) + SLACK,
            "{cluster}: {lod:?}"
        );
    }
    let simplified = dag.lods.iter().filter(|lod| lod.own.error > 0.0).count();
    assert!(simplified > 0);
}

#[test]
fn every_cut_is_watertight_and_far_views_draw_coarser() {
    let (positions, indices) = cube_sphere(CELLS);
    let weld = crate::meshlets::weld(&positions);
    let all: Vec<[u32; 3]> = indices
        .chunks_exact(CORNERS)
        .map(|corners| [corners[0], corners[1], corners[2]])
        .collect();
    assert_eq!(unmatched_edges(&weld, &all), 0, "the source is closed");
    let dag = ClusterDag::build(&positions, &indices);
    let level_of = levels(&dag);
    let mut mixed = 0;
    let mut previous = usize::MAX;
    for distance in DISTANCES {
        let cut = dag.select(&view(distance, PIXELS));
        let drawn = triangles(&dag, &cut);
        assert_eq!(unmatched_edges(&weld, &drawn), 0, "cut at {distance}");
        assert!(
            drawn.len() <= previous,
            "cut at {distance}: {} triangles",
            drawn.len()
        );
        previous = drawn.len();
        let first = cut.first().map(|&cluster| level_of[cluster as usize]);
        mixed += usize::from(
            cut.iter()
                .any(|&cluster| Some(level_of[cluster as usize]) != first),
        );
    }
    assert!(mixed > 0, "no cut mixes levels");
}

#[test]
fn a_sharp_view_draws_level_zero_and_a_blurred_one_the_roots() {
    let (positions, indices) = cube_sphere(CELLS);
    let dag = ClusterDag::build(&positions, &indices);
    let sharp = dag.select(&view(DISTANCES[0], SHARP));
    let leaves: Vec<u32> = dag.level(0).expect("level 0").collect();
    assert_eq!(sharp, leaves);
    // Far out: no coarse sphere holds the eye.
    let blurred = dag.select(&view(DISTANCES[DISTANCES.len() - 1], BLURRED));
    assert_eq!(blurred, roots(&dag));
}

#[test]
fn the_build_is_deterministic() {
    let (positions, indices) = cube_sphere(CELLS);
    assert_eq!(
        ClusterDag::build(&positions, &indices),
        ClusterDag::build(&positions, &indices)
    );
}

#[test]
fn bad_input_gives_an_empty_dag() {
    let (positions, indices) = cube_sphere(CELLS);
    let ragged = &indices[..indices.len() - 1];
    let past = [0, 1, positions.len() as u32];
    for input in [ragged, &past[..], &[][..]] {
        let dag = ClusterDag::build(&positions, input);
        assert!(dag.lods.is_empty() && dag.clusters.meshlets.is_empty());
        assert!(dag.select(&view(DISTANCES[0], PIXELS)).is_empty());
    }
}

#[test]
fn a_projected_error_grows_as_the_eye_nears() {
    let sphere = LodSphere {
        center: [0.0; 3],
        radius: 1.0,
        error: SLACK,
    };
    let near = view(DISTANCES[1], PIXELS).projected_error(&sphere);
    let far = view(DISTANCES[2], PIXELS).projected_error(&sphere);
    assert!(near > far && far > 0.0);
    let inside = view(0.0, PIXELS).projected_error(&sphere);
    assert!(inside.is_infinite());
    let exact = LodSphere {
        error: 0.0,
        ..sphere
    };
    assert_eq!(view(0.0, PIXELS).projected_error(&exact), 0.0);
}
