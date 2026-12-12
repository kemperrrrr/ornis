use super::*;

/// A UV sphere of radius 1 with outward counter-clockwise triangles, laid
/// out like the renderer's (`ornis_render::sphere_soup`): rows of
/// `sectors + 1` vertices from the north pole down, no triangle at the
/// poles' degenerate corners.
fn sphere(sectors: u32, stacks: u32) -> (Vec<[f32; 3]>, Vec<u32>) {
    let mut positions = Vec::new();
    for stack in 0..=stacks {
        let latitude =
            std::f32::consts::FRAC_PI_2 - stack as f32 * std::f32::consts::PI / stacks as f32;
        for sector in 0..=sectors {
            let longitude = sector as f32 * std::f32::consts::TAU / sectors as f32;
            positions.push([
                latitude.cos() * longitude.cos(),
                latitude.cos() * longitude.sin(),
                latitude.sin(),
            ]);
        }
    }
    let mut indices = Vec::new();
    for stack in 0..stacks {
        let (upper, lower) = (stack * (sectors + 1), (stack + 1) * (sectors + 1));
        for sector in 0..sectors {
            if stack != 0 {
                indices.extend([upper + sector, lower + sector, upper + sector + 1]);
            }
            if stack != stacks - 1 {
                indices.extend([upper + sector + 1, lower + sector, lower + sector + 1]);
            }
        }
    }
    (positions, indices)
}

/// The triangles of `indices` offset by `base`, sorted.
fn sorted_triangles(indices: &[u32], base: u32) -> Vec<[u32; 3]> {
    let mut triangles: Vec<[u32; 3]> = indices
        .chunks_exact(TRIANGLE_CORNERS)
        .map(|corners| [corners[0] + base, corners[1] + base, corners[2] + base])
        .collect();
    triangles.sort_unstable();
    triangles
}

/// The triangles of every meshlet of `level`, sorted.
fn level_triangles(set: &MeshletSet, level: usize) -> Vec<[u32; 3]> {
    let mut triangles: Vec<[u32; 3]> = set
        .level(level)
        .unwrap_or_default()
        .iter()
        .flat_map(|meshlet| set.corners(meshlet))
        .collect();
    triangles.sort_unstable();
    triangles
}

/// The positions and indices of one mesh.
type Soup = (Vec<[f32; 3]>, Vec<u32>);

/// Two levels of a sphere, the second after the first's vertices.
fn two_levels() -> (MeshletSet, [Soup; 2]) {
    let levels = [sphere(32, 24), sphere(16, 12)];
    let mut set = MeshletSet::default();
    set.push_level(&levels[0].0, &levels[0].1, 0);
    set.push_level(&levels[1].0, &levels[1].1, levels[0].0.len() as u32);
    (set, levels)
}

#[test]
fn every_triangle_lands_in_exactly_one_meshlet_of_its_level() {
    let (set, levels) = two_levels();
    assert_eq!(set.levels.len(), 2);
    assert_eq!(
        set.levels[0].end, set.levels[1].start,
        "levels back to back"
    );
    assert_eq!(set.levels[1].end as usize, set.meshlets.len());
    let base = levels[0].0.len() as u32;
    assert_eq!(level_triangles(&set, 0), sorted_triangles(&levels[0].1, 0));
    assert_eq!(
        level_triangles(&set, 1),
        sorted_triangles(&levels[1].1, base)
    );
    assert_eq!(set.level(2), None);
}

#[test]
fn meshlets_stay_within_the_limits() {
    let (set, _) = two_levels();
    // 1 472 triangles cannot fit in fewer than 23 meshlets of 64.
    assert!(set.level(0).unwrap_or_default().len() >= 23);
    for meshlet in &set.meshlets {
        assert!((1..=MAX_MESHLET_TRIANGLES as u32).contains(&meshlet.triangle_count));
        assert!((3..=MAX_MESHLET_VERTICES as u32).contains(&meshlet.vertex_count));
        let first = meshlet.triangle_offset as usize;
        let triangles = &set.triangles[first..first + meshlet.triangle_count as usize];
        assert!(
            triangles
                .iter()
                .flatten()
                .all(|&local| u32::from(local) < meshlet.vertex_count)
        );
    }
}

/// Radius every meshlet of the 32 × 24 sphere stays under.
const FINE_PATCH_RADIUS: f32 = 0.9;

#[test]
fn bounding_spheres_hold_every_corner() {
    let (set, levels) = two_levels();
    let positions: Vec<[f32; 3]> = levels.iter().flat_map(|(rows, _)| rows.clone()).collect();
    let fine = set.level(0).unwrap_or_default().len();
    for (index, meshlet) in set.meshlets.iter().enumerate() {
        assert!(meshlet.radius > 0.0, "{meshlet:?}");
        // A fine-level meshlet is a small patch (about 1/23 of the sphere),
        // never two distant ones; coarse patches may approach the radius.
        assert!(
            index >= fine || meshlet.radius < FINE_PATCH_RADIUS,
            "{meshlet:?}"
        );
        for corner in set.corners(meshlet).flatten() {
            let point = positions[corner as usize];
            let distance = (0..3)
                .map(|lane| (point[lane] - meshlet.center[lane]).powi(2))
                .sum::<f32>()
                .sqrt();
            assert!(distance <= meshlet.radius * (1.0 + 1e-4), "{meshlet:?}");
        }
    }
}

#[test]
fn every_meshlet_is_one_connected_patch() {
    let (set, levels) = two_levels();
    let positions: Vec<[f32; 3]> = levels.iter().flat_map(|(rows, _)| rows.clone()).collect();
    for meshlet in &set.meshlets {
        // Flood the triangles over shared vertex positions (the sphere's
        // seam and poles repeat positions) from the first one.
        let triangles: Vec<[[u32; 3]; 3]> = set
            .corners(meshlet)
            .map(|corners| corners.map(|corner| positions[corner as usize].map(f32::to_bits)))
            .collect();
        let mut reached = vec![false; triangles.len()];
        reached[0] = true;
        let mut grew = true;
        while grew {
            grew = false;
            for index in 0..triangles.len() {
                let touches = |other: usize| {
                    reached[other]
                        && triangles[other]
                            .iter()
                            .any(|v| triangles[index].contains(v))
                };
                if !reached[index] && (0..triangles.len()).any(touches) {
                    reached[index] = true;
                    grew = true;
                }
            }
        }
        assert!(reached.iter().all(|&reached| reached), "{meshlet:?}");
    }
}

/// Fewest meshlets of 64 triangles that hold `triangles`, plus a tenth and
/// one: the bound on short meshlets the growth keeps to.
fn meshlet_bound(triangles: usize) -> usize {
    let ideal = triangles.div_ceil(MAX_MESHLET_TRIANGLES);
    ideal + ideal / 10 + 1
}

#[test]
fn few_meshlets_run_short() {
    let (set, levels) = two_levels();
    for (level, (_, indices)) in levels.iter().enumerate() {
        let meshlets = set.level(level).unwrap_or_default();
        let triangles = indices.len() / TRIANGLE_CORNERS;
        assert!(
            meshlets.len() <= meshlet_bound(triangles),
            "level {level}: {} meshlets for {triangles} triangles",
            meshlets.len()
        );
    }
    // The fine level's meshlets average at least nine tenths of 64
    // triangles: each index block the GPU writes is mostly real triangles.
    let fine = set.level(0).unwrap_or_default();
    let held: u32 = fine.iter().map(|meshlet| meshlet.triangle_count).sum();
    let fill = held as f32 / (fine.len() * MAX_MESHLET_TRIANGLES) as f32;
    assert!(fill >= 0.9, "fill {fill}");
}

/// A unit cube with four vertices per face (positions repeated across the
/// hard edges, as a mesh with face normals stores them).
fn faceted_cube() -> (Vec<[f32; 3]>, Vec<u32>) {
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for axis in 0..3 {
        for side in [-1.0, 1.0] {
            let base = positions.len() as u32;
            for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let mut corner = [0.0; 3];
                corner[axis] = side;
                corner[(axis + 1) % 3] = u;
                corner[(axis + 2) % 3] = v;
                positions.push(corner);
            }
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
    (positions, indices)
}

#[test]
fn hard_edges_do_not_cut_meshlets() {
    let (positions, indices) = faceted_cube();
    let mut set = MeshletSet::default();
    set.push_level(&positions, &indices, 0);
    // Twelve triangles over 24 vertices fit one meshlet, which grows
    // across the edges although no index is shared between faces.
    let meshlets = set.level(0).unwrap_or_default();
    assert_eq!(meshlets.len(), 1, "{meshlets:?}");
    assert_eq!(meshlets[0].triangle_count, 12);
    assert_eq!(meshlets[0].vertex_count, 24);
}

/// Whether the cone test of `meshlet` drops it seen from `eye`.
fn cone_drops(meshlet: &Meshlet, eye: [f32; 3]) -> bool {
    let to_centre: Vec<f32> = (0..3)
        .map(|lane| meshlet.center[lane] - eye[lane])
        .collect();
    let distance = to_centre
        .iter()
        .map(|value| value * value)
        .sum::<f32>()
        .sqrt();
    let along: f32 = (0..3)
        .map(|lane| to_centre[lane] * meshlet.cone_axis[lane])
        .sum();
    along >= meshlet.cone_cutoff * distance + meshlet.radius
}

/// Whether the triangle `corners` faces away from `eye` (counter-clockwise
/// fronts).
fn faces_away(positions: &[[f32; 3]], corners: [u32; 3], eye: [f32; 3]) -> bool {
    let [a, b, c] = corners.map(|corner| glam::Vec3::from_array(positions[corner as usize]));
    let normal = (b - a).cross(c - a);
    normal.dot(glam::Vec3::from_array(eye) - a) <= 0.0
}

#[test]
fn the_cone_test_drops_only_meshlets_facing_away() {
    let (positions, indices) = sphere(32, 24);
    let mut set = MeshletSet::default();
    set.push_level(&positions, &indices, 0);
    let mut dropped = 0;
    for eye in [
        [3.0, 0.0, 0.0],
        [0.0, -2.0, 1.5],
        [-1.2, 0.7, -1.1],
        [0.0, 0.0, 9.0],
    ] {
        for meshlet in set
            .meshlets
            .iter()
            .filter(|meshlet| cone_drops(meshlet, eye))
        {
            dropped += 1;
            for corners in set.corners(meshlet) {
                assert!(
                    faces_away(&positions, corners, eye),
                    "{meshlet:?} from {eye:?}"
                );
            }
        }
    }
    // About a fifth of the sphere per eye: the cap facing away, less the
    // meshlets the cone's spread and the sphere's radius keep.
    assert!(
        dropped * 2 >= set.meshlets.len(),
        "{dropped} of 4 × {}",
        set.meshlets.len()
    );
}

#[test]
fn degenerate_triangles_and_bad_input_leave_meshlets_out() {
    let (positions, mut indices) = sphere(16, 12);
    let clean = sorted_triangles(&indices, 0);
    indices.extend([0, 0, 1, 5, 6, 5]);
    let mut set = MeshletSet::default();
    set.push_level(&positions, &indices, 0);
    assert_eq!(level_triangles(&set, 0), clean);
    let past = [indices.as_slice(), &[0, 1, positions.len() as u32]].concat();
    set.push_level(&positions, &past, 0);
    set.push_level(&positions, &indices[1..], 0);
    let mut broken = positions.clone();
    broken[3][1] = f32::NAN;
    set.push_level(&broken, &indices, 0);
    set.push_level(&[], &[], 0);
    // Vertex numbers past `u32::MAX` once offset.
    set.push_level(&positions, &indices, u32::MAX - 2);
    for level in 1..6 {
        assert_eq!(
            set.level(level).map(<[Meshlet]>::len),
            Some(0),
            "level {level}"
        );
    }
}

#[test]
fn the_split_is_deterministic() {
    assert_eq!(two_levels().0, two_levels().0);
}
