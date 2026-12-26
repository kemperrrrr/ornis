use std::collections::{BTreeMap, BTreeSet};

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
/// How far the measured distance to the source may exceed a cluster's
/// error (the simplifier's error is an estimate taken at the vertices).
const ESTIMATE: f32 = 2.0;
/// Offset of the second sphere of the two-sphere mesh (no overlap).
const APART: [f32; 3] = [3.0, 0.0, 0.0];
/// A stuck ratio under the usual simplification result, so many groups
/// stick and go on to mix with newer clusters.
const STICKY: f32 = 0.5;
/// Cube faces of the two-primitive patch (adjacent: they share a seam),
/// one primitive each.
const PRIMITIVES: [usize; 2] = [0, 2];
/// Pixels per unit of the views that pick each primitive's cut on its own
/// (from level 0 to the roots), at [`DISTANCES`]`[3]`.
const STEPS: [f32; 8] = [1.0e12, 3.0e4, 1.0e4, 3.0e3, 1.0e3, 300.0, 100.0, 1.0e-12];
/// Frequency of the curved texture coordinates of the flat grid.
const WAVES: f32 = 3.0;
/// Errors of the flat grid simplified on positions alone stay under this
/// (the plane's collapses are exact up to rounding).
const FLAT: f32 = 1.0e-4;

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

/// A triangle mesh: positions and a triangle list.
type Mesh = (Vec<[f32; 3]>, Vec<u32>);

/// The `faces` of a cube of `cells` × `cells` quads per face projected on
/// the unit sphere, each face its own vertices (a seam along every cube
/// edge, the positions there bit-identical across faces). All six faces
/// make a closed sphere, fewer an open patch.
fn cube_faces(cells: u32, faces: &[[[f32; 3]; 3]]) -> Mesh {
    let row = cells + 1;
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for [normal, u, v] in faces {
        let base = positions.len() as u32;
        for j in 0..row {
            for i in 0..row {
                let (a, b) = (lane(i, cells), lane(j, cells));
                let point: [f32; 3] =
                    std::array::from_fn(|axis| normal[axis] + a * u[axis] + b * v[axis]);
                positions.push(point.map(|x| x / length(point)));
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

/// The closed cube sphere of `cells` quads per face edge.
fn cube_sphere(cells: u32) -> Mesh {
    cube_faces(cells, &FACES)
}

/// Two cube spheres [`APART`], one mesh of two components.
fn two_spheres() -> Mesh {
    let (mut positions, mut indices) = cube_sphere(CELLS);
    let count = positions.len() as u32;
    let moved: Vec<[f32; 3]> = positions
        .iter()
        .map(|point| std::array::from_fn(|axis| point[axis] + APART[axis]))
        .collect();
    let second: Vec<u32> = indices.iter().map(|&vertex| vertex + count).collect();
    positions.extend(moved);
    indices.extend(second);
    (positions, indices)
}

/// The first cube face as a flat `cells` × `cells` grid in the z = 0 plane,
/// with curved texture coordinates.
fn flat_grid(cells: u32) -> (Mesh, Vec<[f32; 2]>) {
    let (_, indices) = cube_faces(cells, &FACES[..1]);
    let row = cells + 1;
    let point = |vertex: u32| [lane(vertex % row, cells), lane(vertex / row, cells), 0.0];
    let positions: Vec<[f32; 3]> = (0..row * row).map(point).collect();
    let uv = |point: &[f32; 3]| [(point[0] * WAVES).sin(), (point[1] * WAVES).cos()];
    let uvs = positions.iter().map(uv).collect();
    ((positions, indices), uvs)
}

/// Grid line `index` of `cells` on a cube face, in `[-1, 1]`.
fn lane(index: u32, cells: u32) -> f32 {
    2.0 * index as f32 / cells as f32 - 1.0
}

/// Length of `point`.
fn length(point: [f32; 3]) -> f32 {
    point.iter().map(|x| x * x).sum::<f32>().sqrt()
}

/// The triangles of the triangle list `indices`.
fn corners(indices: &[u32]) -> Vec<[u32; 3]> {
    let chunks = indices.chunks_exact(CORNERS);
    chunks
        .map(|corner| [corner[0], corner[1], corner[2]])
        .collect()
}

/// Directed edges (by welded position) of `triangles`.
fn edges(weld: &[u32], triangles: &[[u32; 3]]) -> BTreeMap<(u32, u32), u32> {
    let mut edges = BTreeMap::new();
    for triangle in triangles {
        let welded = triangle.map(|vertex| weld[vertex as usize]);
        for (from, to) in [(0, 1), (1, 2), (2, 0)] {
            *edges.entry((welded[from], welded[to])).or_default() += 1;
        }
    }
    edges
}

/// Welded vertices on the open boundary of `triangles` (edges without a
/// reverse copy).
fn boundary(weld: &[u32], triangles: &[[u32; 3]]) -> BTreeSet<u32> {
    let edges = edges(weld, triangles);
    let open = edges.keys().filter(|&&(a, b)| !edges.contains_key(&(b, a)));
    open.flat_map(|&(a, b)| [a, b]).collect()
}

/// Directed edges (by welded position) of `triangles` that are cracks or
/// overlaps: used twice, or without a reverse copy away from the source's
/// `rim` (its boundary vertices). `0` for a consistently wound surface
/// that covers the source without gaps.
fn cracks(weld: &[u32], triangles: &[[u32; 3]], rim: &BTreeSet<u32>) -> usize {
    let edges = edges(weld, triangles);
    let on_rim = |a: u32, b: u32| rim.contains(&a) && rim.contains(&b);
    let paired = |a: u32, b: u32| edges.get(&(b, a)) == Some(&1);
    edges
        .iter()
        .filter(|&(&(a, b), &count)| count != 1 || !(paired(a, b) || on_rim(a, b)))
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

/// Checks the cuts of `dag`, built over `mesh`, at every test distance:
/// each covers the source without cracks or overlaps, and none draws more
/// triangles than a nearer one. Returns how many cuts mix levels.
fn check_cuts(dag: &ClusterDag, mesh: &Mesh) -> usize {
    let (positions, indices) = mesh;
    let weld = crate::meshlets::weld(positions);
    let source = corners(indices);
    let rim = boundary(&weld, &source);
    assert_eq!(
        cracks(&weld, &source, &rim),
        0,
        "the source is a clean surface"
    );
    let level_of = levels(dag);
    let mut mixed = 0;
    let mut previous = usize::MAX;
    for distance in DISTANCES {
        let cut = dag.select(&view(distance, PIXELS));
        let drawn = triangles(dag, &cut);
        assert_eq!(cracks(&weld, &drawn, &rim), 0, "cut at {distance}");
        assert!(
            drawn.len() <= previous,
            "cut at {distance}: {} triangles",
            drawn.len()
        );
        previous = drawn.len();
        let first = cut.first().map(|&cluster| level_of[cluster as usize]);
        let other = |cluster: &u32| Some(level_of[*cluster as usize]) != first;
        mixed += usize::from(cut.iter().any(other));
    }
    mixed
}

/// Clusters whose group was stuck at least once before it simplified:
/// clusters whose parent is the own sphere of a cluster two or more levels
/// up, and the groups (parents) whose members come from several levels.
fn stuck(dag: &ClusterDag) -> (usize, usize) {
    let level_of = levels(dag);
    let mut made_at = BTreeMap::new();
    let mut member_levels: BTreeMap<_, BTreeSet<usize>> = BTreeMap::new();
    for (cluster, lod) in dag.lods.iter().enumerate() {
        let own = lod.own.center.map(f32::to_bits);
        made_at.insert((own, lod.own.error.to_bits()), level_of[cluster]);
    }
    let mut late = 0;
    for (cluster, lod) in dag.lods.iter().enumerate() {
        let parent = (
            lod.parent.center.map(f32::to_bits),
            lod.parent.error.to_bits(),
        );
        let Some(&made) = made_at.get(&parent) else {
            continue;
        };
        late += usize::from(made > level_of[cluster] + 1);
        member_levels
            .entry(parent)
            .or_default()
            .insert(level_of[cluster]);
    }
    let mixed = member_levels
        .values()
        .filter(|levels| levels.len() > 1)
        .count();
    (late, mixed)
}

/// The largest ratio of a cluster's measured distance from the unit-sphere
/// source to its own error. The distance is a lower bound: how far the
/// centroid and the edge midpoints of its triangles sink below the sphere,
/// less the most the source's own triangles sink.
fn worst_estimate(dag: &ClusterDag, mesh: &Mesh) -> f32 {
    let (positions, indices) = mesh;
    let sink = |triangle: [u32; 3]| {
        let [a, b, c] = triangle.map(|vertex| positions[vertex as usize]);
        let points: [[f32; 3]; 4] = [
            std::array::from_fn(|axis| (a[axis] + b[axis] + c[axis]) / 3.0),
            std::array::from_fn(|axis| (a[axis] + b[axis]) / 2.0),
            std::array::from_fn(|axis| (b[axis] + c[axis]) / 2.0),
            std::array::from_fn(|axis| (c[axis] + a[axis]) / 2.0),
        ];
        points
            .map(|point| 1.0 - length(point))
            .into_iter()
            .fold(0.0, f32::max)
    };
    let floor = corners(indices).into_iter().map(sink).fold(0.0, f32::max);
    let mut worst = 0.0_f32;
    for (meshlet, lod) in dag.clusters.meshlets.iter().zip(&dag.lods) {
        let depth = dag.clusters.corners(meshlet).map(sink).fold(0.0, f32::max) - floor;
        if lod.own.error > 0.0 {
            worst = worst.max(depth / lod.own.error);
        } else {
            assert!(depth <= SLACK, "an exact cluster sinks {depth}");
        }
    }
    worst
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
    assert!(dag.clusters.levels.len() <= DagOptions::DEFAULT.max_levels);
}

#[test]
fn errors_and_spheres_grow_towards_the_roots() {
    let (positions, indices) = cube_sphere(CELLS);
    let dag = ClusterDag::build(&positions, &indices);
    for (cluster, lod) in dag.lods.iter().enumerate() {
        let (own, parent) = (lod.own, lod.parent);
        assert!(parent.error >= own.error, "{cluster}: {lod:?}");
        let offset: [f32; 3] = std::array::from_fn(|lane| parent.center[lane] - own.center[lane]);
        let reach = length(offset) + own.radius;
        assert!(
            reach <= parent.radius * (1.0 + SLACK) + SLACK,
            "{cluster}: {lod:?}"
        );
    }
    let simplified = dag.lods.iter().filter(|lod| lod.own.error > 0.0).count();
    assert!(simplified > 0);
}

#[test]
fn errors_estimate_the_distance_to_the_source() {
    for mesh in [cube_sphere(CELLS), cube_faces(CELLS, &FACES[..1])] {
        let dag = ClusterDag::build(&mesh.0, &mesh.1);
        let worst = worst_estimate(&dag, &mesh);
        assert!(
            worst > 0.0 && worst <= ESTIMATE,
            "distance / error up to {worst}"
        );
    }
}

#[test]
fn every_cut_is_watertight_and_far_views_draw_coarser() {
    let mesh = cube_sphere(CELLS);
    let dag = ClusterDag::build(&mesh.0, &mesh.1);
    assert!(check_cuts(&dag, &mesh) > 0, "no cut mixes levels");
}

#[test]
fn open_and_disconnected_meshes_cut_cleanly() {
    let patch = cube_faces(CELLS, &FACES[..2 + 1]);
    for mesh in [patch, two_spheres()] {
        let dag = ClusterDag::build(&mesh.0, &mesh.1);
        assert!(dag.clusters.levels.len() > 2, "{:?}", dag.clusters.levels);
        // Uniform small meshes may switch levels all at once: no mixing
        // demanded here.
        check_cuts(&dag, &mesh);
    }
}

#[test]
fn stuck_groups_join_newer_clusters_and_still_cut_cleanly() {
    let mesh = cube_sphere(CELLS);
    let options = DagOptions {
        stuck_ratio: STICKY,
        ..DagOptions::DEFAULT
    };
    let plain = DagAttributes::default();
    let dag = ClusterDag::build_with(&mesh.0, &mesh.1, &plain, &options);
    let (late, mixed) = stuck(&dag);
    assert!(late > 0 && mixed > 0, "late {late}, mixed groups {mixed}");
    check_cuts(&dag, &mesh);
    assert!(dag.clusters.levels.len() <= options.max_levels);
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
fn one_cluster_is_its_own_root() {
    let (positions, indices) = cube_sphere(1);
    let dag = ClusterDag::build(&positions, &indices);
    assert_eq!(dag.clusters.levels, vec![0..1_u32]);
    assert_eq!(dag.select(&view(DISTANCES[0], SHARP)), [0]);
    assert_eq!(dag.select(&view(DISTANCES[0], BLURRED)), [0]);
}

#[test]
fn the_build_is_deterministic_and_ignores_degenerate_triangles() {
    let (positions, indices) = cube_sphere(CELLS);
    let dag = ClusterDag::build(&positions, &indices);
    assert_eq!(dag, ClusterDag::build(&positions, &indices));
    let mut padded = vec![0, 0, 1];
    padded.extend_from_slice(&indices);
    padded.extend([2, 1, 2]);
    assert_eq!(dag, ClusterDag::build(&positions, &padded));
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
    let root = LodSphere {
        error: f32::INFINITY,
        ..sphere
    };
    let far_out = view(DISTANCES[DISTANCES.len() - 1], BLURRED);
    assert!(far_out.projected_error(&root).is_infinite());
}

#[test]
fn primitives_sharing_a_seam_cut_without_cracks_on_their_own() {
    let (positions, indices) = cube_faces(CELLS, &PRIMITIVES.map(|face| FACES[face]));
    let weld = crate::meshlets::weld(&positions);
    let source = corners(&indices);
    let rim = boundary(&weld, &source);
    let (first, second) = indices.split_at(indices.len() / PRIMITIVES.len());
    let cracked = |options: &DagOptions| {
        let plain = DagAttributes::default();
        let dags = [first, second]
            .map(|primitive| ClusterDag::build_with(&positions, primitive, &plain, options));
        let mut cracked = 0;
        for a in STEPS {
            for b in STEPS {
                let cut = |dag: &ClusterDag, pixels| {
                    triangles(dag, &dag.select(&view(DISTANCES[3], pixels)))
                };
                let mut drawn = cut(&dags[0], a);
                drawn.extend(cut(&dags[1], b));
                cracked += usize::from(cracks(&weld, &drawn, &rim) > 0);
            }
        }
        cracked
    };
    assert_eq!(cracked(&DagOptions::DEFAULT), 0);
    // The failure the lock prevents: unlocked seams thin out on their own.
    let unlocked = DagOptions {
        lock_open_boundary: false,
        ..DagOptions::DEFAULT
    };
    assert!(cracked(&unlocked) > 0);
}

#[test]
fn attributes_weigh_into_the_simplification_and_its_errors() {
    let ((positions, indices), uvs) = flat_grid(CELLS);
    let worst = |dag: &ClusterDag| {
        dag.lods()
            .iter()
            .map(|lod| lod.own.error)
            .fold(0.0, f32::max)
    };
    let plain = ClusterDag::build(&positions, &indices);
    assert!(plain.clusters().levels.len() > 2);
    assert!(
        worst(&plain) < FLAT,
        "a plane simplifies exactly: {}",
        worst(&plain)
    );
    let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    let attributes = DagAttributes {
        normals: Some(&normals),
        uvs: Some(&uvs),
        skin: None,
    };
    let textured = ClusterDag::build_with_attributes(&positions, &indices, &attributes);
    assert!(textured.clusters().levels.len() > 2);
    assert!(worst(&textured) > FLAT, "the texture coordinates curve");
    assert_ne!(plain.clusters(), textured.clusters());
    check_cuts(&textured, &(positions, indices));
}

#[test]
fn non_finite_or_mismatched_input_gives_an_empty_dag() {
    let ((positions, indices), uvs) = flat_grid(CELLS);
    let mut holed = positions.clone();
    holed[1] = [f32::NAN, 0.0, 0.0];
    let mut far = positions.clone();
    far[1] = [f32::INFINITY, 0.0, 0.0];
    let empty = ClusterDag::build(&positions, &[]);
    assert!(empty.lods().is_empty() && empty.clusters().meshlets.is_empty());
    for points in [&holed, &far] {
        assert_eq!(ClusterDag::build(points, &indices), empty);
    }
    let mut bent = uvs.clone();
    bent[1] = [0.0, f32::NAN];
    let short = &uvs[1..];
    for uvs in [&bent[..], short] {
        let attributes = DagAttributes {
            normals: None,
            uvs: Some(uvs),
            skin: None,
        };
        let dag = ClusterDag::build_with_attributes(&positions, &indices, &attributes);
        assert_eq!(dag, empty);
    }
}

/// Rigid two-bone skinning of the flat grid: joint 0 at and left of the
/// middle column, joint 1 right of it.
fn bone_grid(cells: u32) -> (Vec<[u16; 4]>, Vec<[f32; 4]>) {
    let row = cells + 1;
    let lanes = |vertex: u32| {
        let weights = if vertex % row > cells / 2 {
            [0.0, 1.0, 0.0, 0.0]
        } else {
            [1.0, 0.0, 0.0, 0.0]
        };
        ([0, 1, 0, 0], weights)
    };
    (0..row * row).map(lanes).unzip()
}

/// Every source vertex the clusters of `level` are drawn from.
fn level_vertices(dag: &ClusterDag, level: usize) -> BTreeSet<u32> {
    let set = &dag.clusters;
    let range = dag.level(level).expect("the level exists");
    range
        .flat_map(|cluster| {
            set.meshlet_vertices(&set.meshlets[cluster as usize])
                .iter()
                .copied()
        })
        .collect()
}

#[test]
fn skinning_locks_the_dominant_joint_boundary_at_every_level() {
    let ((positions, indices), _) = flat_grid(CELLS);
    let (joints, weights) = bone_grid(CELLS);
    let attributes = DagAttributes {
        normals: None,
        uvs: None,
        skin: Some(DagSkin {
            joints: &joints,
            weights: &weights,
        }),
    };
    let (dag, history) = ClusterDag::build_with_provenance(&positions, &indices, &attributes);
    assert!(!dag.lods().is_empty(), "the skinning lanes are valid");
    // The interior vertices either side of the joint seam: the outer rim
    // is locked by the open boundary either way, these are not.
    let row = CELLS + 1;
    let boundary: BTreeSet<u32> = (1..CELLS)
        .flat_map(|j| [j * row + CELLS / 2, j * row + CELLS / 2 + 1])
        .collect();
    for level in 0..dag.clusters().levels.len() {
        let present = level_vertices(&dag, level);
        assert!(
            boundary.iter().all(|vertex| present.contains(vertex)),
            "level {level} keeps the joint boundary"
        );
    }
    // Without the lanes the same plane collapses across the seam: the
    // build differs, and its cuts still verify as frontiers.
    let plain = ClusterDag::build(&positions, &indices);
    assert_ne!(plain.clusters(), dag.clusters());
    check_cuts(&dag, &(positions, indices));
    for distance in DISTANCES {
        let cut = dag.select(&view(distance, PIXELS));
        assert!(history.is_frontier(&cut), "distance {distance}");
    }
}

#[test]
fn skinning_locks_split_twins_with_different_lanes() {
    let ((mut positions, mut indices), _) = flat_grid(CELLS);
    let row = CELLS + 1;
    // Split copies of the middle column carry the other bone's lanes:
    // the right half's triangles use them, so no edge joins the copies
    // across the seam and only the twin lock can keep both sides.
    let first_twin = positions.len() as u32;
    for j in 0..row {
        let seam = j * row + CELLS / 2;
        positions.push(positions[seam as usize]);
    }
    for triangle in indices.chunks_exact_mut(CORNERS) {
        let right = triangle.iter().any(|&vertex| vertex % row > CELLS / 2);
        if right {
            for corner in triangle.iter_mut() {
                if *corner % row == CELLS / 2 {
                    *corner = first_twin + *corner / row;
                }
            }
        }
    }
    let (mut joints, mut weights) = bone_grid(CELLS);
    for _ in 0..row {
        joints.push([0, 1, 0, 0]);
        weights.push([0.0, 1.0, 0.0, 0.0]);
    }
    let attributes = DagAttributes {
        normals: None,
        uvs: None,
        skin: Some(DagSkin {
            joints: &joints,
            weights: &weights,
        }),
    };
    let dag = ClusterDag::build_with_attributes(&positions, &indices, &attributes);
    assert!(!dag.lods().is_empty(), "the skinning lanes are valid");
    let twins: BTreeSet<u32> = (1..CELLS)
        .flat_map(|j| [j * row + CELLS / 2, first_twin + j])
        .collect();
    for level in 0..dag.clusters().levels.len() {
        let present = level_vertices(&dag, level);
        assert!(
            twins.iter().all(|vertex| present.contains(vertex)),
            "level {level} keeps both seam copies"
        );
    }
    check_cuts(&dag, &(positions, indices));
}

#[test]
fn invalid_skinning_gives_an_empty_dag() {
    let ((positions, indices), _) = flat_grid(CELLS);
    let (joints, weights) = bone_grid(CELLS);
    let empty = ClusterDag::build(&positions, &[]);
    let mut negative = weights.clone();
    negative[1][0] = -1.0;
    let mut not_finite = weights.clone();
    not_finite[1][0] = f32::NAN;
    let silent = vec![[0.0; 4]; weights.len()];
    for (joints, weights) in [
        (&joints[1..], &weights[..]),
        (&joints[..], &weights[1..]),
        (&joints[..], &negative[..]),
        (&joints[..], &not_finite[..]),
        (&joints[..], &silent[..]),
    ] {
        let attributes = DagAttributes {
            normals: None,
            uvs: None,
            skin: Some(DagSkin { joints, weights }),
        };
        let dag = ClusterDag::build_with_attributes(&positions, &indices, &attributes);
        assert_eq!(dag, empty);
    }
}

#[test]
fn split_vertices_keep_every_triangle_on_its_side_of_the_seam() {
    // Every cube face has its own vertices: a seam along each cube edge.
    let (positions, indices) = cube_sphere(CELLS);
    let face_size = positions.len() as u32 / FACES.len() as u32;
    let dag = ClusterDag::build(&positions, &indices);
    let all: Vec<u32> = (0..dag.lods().len() as u32).collect();
    for triangle in triangles(&dag, &all) {
        let faces = triangle.map(|vertex| vertex / face_size);
        assert!(faces.iter().all(|&face| face == faces[0]), "{triangle:?}");
    }
}

/// The GPU records follow the clusters: each carries its bounds word for
/// word, a root's infinite parent error turned negative.
#[test]
fn the_gpu_records_carry_the_bounds_in_cluster_order() {
    let (positions, indices) = cube_sphere(CELLS);
    let dag = ClusterDag::build(&positions, &indices);
    let words = dag.gpu_lods();
    assert_eq!(words.len(), dag.lods.len() * GPU_LOD_WORDS);
    let roots = roots(&dag);
    for (cluster, record) in words.chunks_exact(GPU_LOD_WORDS).enumerate() {
        let lod = &dag.lods[cluster];
        let [ox, oy, oz] = lod.own.center;
        let [px, py, pz] = lod.parent.center;
        let parent_error = if roots.contains(&(cluster as u32)) {
            GPU_ROOT_ERROR
        } else {
            lod.parent.error
        };
        let expected = [
            ox,
            oy,
            oz,
            lod.own.radius,
            px,
            py,
            pz,
            lod.parent.radius,
            lod.own.error,
            parent_error,
            0.0,
            0.0,
        ];
        assert_eq!(record, expected, "cluster {cluster}");
    }
}

mod bvh;

mod provenance;
