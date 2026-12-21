//! Shading-normal recomputation and physics-view extraction.
//!
//! Normals are editor-side attributes: the kernel drops them, so they are
//! rebuilt after every topological op, either for the whole mesh or for a
//! dirty region plus its one-ring seam. [`NormalMode`] selects the rule:
//! smooth area-weighted averages (the legacy behavior), flat face normals,
//! angle-limited auto-smoothing, or keeping imported normals untouched.

use std::collections::HashSet;

use crate::mesh_data::{TRIANGLE_VERTS, VEC3_COMPONENTS};

mod split;

/// Normal used when neither a face nor a stored normal gives a direction.
pub(super) const FALLBACK_NORMAL: [f32; 3] = [0.0, 1.0, 0.0];

/// How a mesh's shading normals are produced.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NormalMode {
    /// Area-weighted average over every face touching a vertex (legacy).
    Smooth,
    /// One normal per triangle: every triangle corner becomes its own
    /// vertex, so faces never share a normal.
    Flat,
    /// Average only across edges whose adjacent faces differ by at most
    /// `angle_degrees`; sharper edges split the vertex.
    AutoSmooth {
        /// Largest dihedral angle (degrees) that still averages.
        angle_degrees: f32,
    },
    /// Keep the normals already stored on the mesh (`NORMAL` from a source
    /// file): nothing is recomputed.
    Imported,
}

impl NormalMode {
    /// Whether applying this mode rebuilds the vertex/index arrays.
    ///
    /// [`Self::Flat`] and [`Self::AutoSmooth`] duplicate vertices to hold
    /// several normals per position; [`Self::Smooth`] and [`Self::Imported`]
    /// keep the topology.
    pub const fn splits_vertices(self) -> bool {
        matches!(self, Self::Flat | Self::AutoSmooth { .. })
    }
}

/// Recompute shading normals in place according to `mode`.
///
/// [`NormalMode::Smooth`] is the legacy behavior: with `faces == None`
/// every normal is rebuilt; with `Some(faces)` only vertices of those faces
/// are rewritten, but accumulation runs over the one-ring seam (all faces
/// touching those vertices) so region borders shade continuously.
///
/// [`NormalMode::Flat`] and [`NormalMode::AutoSmooth`] rebuild the whole mesh
/// (splitting vertices changes the index list, which a region-limited pass
/// cannot express): `faces` is ignored. [`NormalMode::Imported`] is a no-op.
pub fn recompute_normals(mesh: &mut crate::MeshData, faces: Option<&[u32]>, mode: NormalMode) {
    if mode.splits_vertices() {
        *mesh = split::split_normals(mesh, mode);
    } else if matches!(mode, NormalMode::Smooth) {
        recompute_smooth(mesh, faces);
    }
}

/// Legacy smooth recompute (whole mesh or a dirty region plus seam).
fn recompute_smooth(mesh: &mut crate::MeshData, faces: Option<&[u32]>) {
    let tri_count = mesh.triangle_count();
    let Some(faces) = faces else {
        accumulate_all(mesh, 0..tri_count);
        return;
    };
    let mut verts = HashSet::new();
    for &f in faces {
        let f = f as usize;
        if f >= tri_count {
            continue;
        }
        for k in 0..TRIANGLE_VERTS {
            verts.insert(mesh.indices[TRIANGLE_VERTS * f + k]);
        }
    }
    if verts.is_empty() {
        return;
    }
    // Seam: every face touching a dirty vertex contributes.
    let mut seam = Vec::new();
    for f in 0..tri_count {
        if (0..TRIANGLE_VERTS).any(|k| verts.contains(&mesh.indices[TRIANGLE_VERTS * f + k])) {
            seam.push(f);
        }
    }
    // Zero only dirty vertices, accumulate over the seam, normalize dirty.
    let zero = [0.0f32; VEC3_COMPONENTS];
    for &v in &verts {
        mesh.normals[v as usize] = zero;
    }
    accumulate_faces(mesh, &seam, Some(&verts));
    for &v in &verts {
        let v = v as usize;
        let n = mesh.normals[v];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len > f32::EPSILON {
            mesh.normals[v] = [n[0] / len, n[1] / len, n[2] / len];
        } else {
            mesh.normals[v] = FALLBACK_NORMAL;
        }
    }
}

/// Extract vertex/triangle arrays for `TriMesh::from_indexed`-style import.
///
/// Returns positions as [`glam::Vec3`] and triangles as index triples.
pub fn to_physics_arrays(mesh: &crate::MeshData) -> (Vec<glam::Vec3>, Vec<[u32; 3]>) {
    let verts = mesh
        .positions
        .iter()
        .map(|p| glam::Vec3::new(p[0], p[1], p[2]))
        .collect();
    let tris = mesh
        .indices
        .chunks_exact(TRIANGLE_VERTS)
        .map(|c| [c[0], c[1], c[2]])
        .collect();
    (verts, tris)
}

/// Budget-gated [`to_physics_arrays`]: over-budget meshes are denied BEFORE
/// any allocation, so a huge edit never hitches the frame building physics
/// arrays it cannot use. The caller keeps the old collider and retries
/// ([`RefitDecision::Defer`](crate::RefitDecision)) on a later frame or in
/// a background pass.
///
/// # Errors
///
/// Returns [`RefitDefer`](crate::RefitDefer) when `mesh.triangle_count()`
/// exceeds the budget. Never panics on size: the count check precedes the
/// conversion.
pub fn to_physics_arrays_gated(
    mesh: &crate::MeshData,
    budget: &crate::RefitBudget,
) -> Result<(Vec<glam::Vec3>, Vec<[u32; 3]>), crate::RefitDefer> {
    let tris = mesh.triangle_count();
    if budget.decide(tris) == crate::RefitDecision::Defer {
        return Err(crate::RefitDefer {
            tris,
            max_tris: budget.max_tris,
        });
    }
    Ok(to_physics_arrays(mesh))
}

/// Zero all normals, accumulate over `range`, normalize everything.
fn accumulate_all(mesh: &mut crate::MeshData, range: std::ops::Range<usize>) {
    for n in &mut mesh.normals {
        *n = [0.0; VEC3_COMPONENTS];
    }
    let faces: Vec<usize> = range.collect();
    accumulate_faces(mesh, &faces, None);
    for n in &mut mesh.normals {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len > f32::EPSILON {
            *n = [n[0] / len, n[1] / len, n[2] / len];
        } else {
            *n = FALLBACK_NORMAL;
        }
    }
}

/// `a × b`.
pub(super) fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Euclidean length of a 3-vector.
pub(super) fn length(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Add each face's area-weighted (unnormalized cross product) normal to its
/// corners; when `filter` is set, only those vertices accumulate.
fn accumulate_faces(mesh: &mut crate::MeshData, faces: &[usize], filter: Option<&HashSet<u32>>) {
    for &f in faces {
        let [a, b, c] = [
            mesh.indices[TRIANGLE_VERTS * f],
            mesh.indices[TRIANGLE_VERTS * f + 1],
            mesh.indices[TRIANGLE_VERTS * f + 2],
        ];
        let pa = mesh.positions[a as usize];
        let pb = mesh.positions[b as usize];
        let pc = mesh.positions[c as usize];
        let ab = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let ac = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        // Cross product magnitude equals 2x triangle area: planar regions
        // correctly outweigh slivers without an explicit area pass.
        let n = cross(ab, ac);
        for v in [a, b, c] {
            if filter.is_some_and(|set| !set.contains(&v)) {
                continue;
            }
            let dst = &mut mesh.normals[v as usize];
            dst[0] += n[0];
            dst[1] += n[1];
            dst[2] += n[2];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One axis-aligned unit of the cube normal: `±1` on `axis`.
    fn axis_normal(axis: usize, positive: bool) -> [f32; 3] {
        let mut n = [0.0; 3];
        n[axis] = if positive { 1.0 } else { -1.0 };
        n
    }

    /// Distinct normals rounded to 1e-4, as a sorted set for comparison.
    fn distinct_normals(mesh: &crate::MeshData) -> Vec<[i32; 3]> {
        let mut seen: Vec<[i32; 3]> = mesh
            .normals
            .iter()
            .map(|n| {
                n.map(|x| {
                    let scaled = x * 10_000.0;
                    if scaled.abs() < 0.5 {
                        0
                    } else {
                        scaled.round() as i32
                    }
                })
            })
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    }

    #[test]
    fn full_recompute_yields_unit_normals() {
        let mut mesh = crate::MeshData::unit_box();
        recompute_normals(&mut mesh, None, NormalMode::Smooth);
        for n in &mesh.normals {
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-5, "len {len}");
        }
    }

    #[test]
    fn regional_recompute_matches_full() {
        let mut full = crate::MeshData::unit_box();
        recompute_normals(&mut full, None, NormalMode::Smooth);
        let mut part = crate::MeshData::unit_box();
        let faces: Vec<u32> = (0..part.triangle_count() as u32).collect();
        recompute_normals(&mut part, Some(&faces), NormalMode::Smooth);
        assert_eq!(full.normals, part.normals);
    }

    #[test]
    fn imported_mode_keeps_stored_normals() {
        let mut mesh = crate::MeshData::unit_box();
        mesh.normals = vec![[0.0, 0.0, 1.0]; mesh.vertex_count()];
        let before = mesh.normals.clone();
        let indices = mesh.indices.clone();
        recompute_normals(&mut mesh, None, NormalMode::Imported);
        assert_eq!(mesh.normals, before);
        assert_eq!(mesh.indices, indices, "imported keeps topology");
    }

    #[test]
    fn cube_flat_has_six_face_normals() {
        let mut mesh = welded_cube();
        recompute_normals(&mut mesh, None, NormalMode::Flat);
        mesh.validate().expect("flat split stays valid");
        assert_eq!(mesh.vertex_count(), 36, "one vertex per triangle corner");
        for tri in mesh.indices.chunks_exact(TRIANGLE_VERTS) {
            let n = mesh.normals[tri[0] as usize];
            for &index in &tri[1..] {
                assert_eq!(mesh.normals[index as usize], n, "one normal per face");
            }
        }
        let mut expected: Vec<[i32; 3]> = (0..3)
            .flat_map(|axis| [axis_normal(axis, true), axis_normal(axis, false)])
            .map(|n| n.map(|x| (x * 10_000.0) as i32))
            .collect();
        expected.sort_unstable();
        assert_eq!(distinct_normals(&mesh), expected);
    }

    /// Cube as 8 shared corners (the `unit_box` fixture duplicates per face,
    /// which hides cross-face averaging).
    fn welded_cube() -> crate::MeshData {
        let h = 0.5;
        let positions = vec![
            [-h, -h, -h],
            [h, -h, -h],
            [h, h, -h],
            [-h, h, -h],
            [-h, -h, h],
            [h, -h, h],
            [h, h, h],
            [-h, h, h],
        ];
        // Per face [a, b, c, d] (CCW from outside): (a, c, b), (a, d, c).
        let faces = [
            [0, 1, 2, 3],
            [5, 4, 7, 6],
            [4, 0, 3, 7],
            [1, 5, 6, 2],
            [4, 5, 1, 0],
            [3, 2, 6, 7],
        ];
        let mut indices = Vec::new();
        for [a, b, c, d] in faces {
            indices.extend([a, c, b, a, d, c]);
        }
        crate::MeshData {
            normals: vec![[0.0, 1.0, 0.0]; positions.len()],
            uvs: vec![[0.0; 2]; positions.len()],
            positions,
            indices,
        }
    }

    #[test]
    fn cube_smooth_points_outward_from_every_corner() {
        // A quad split shares its diagonal, so corner weights are not
        // uniform and the exact diagonal is not expected here (see the
        // octahedron test). What must hold: unit, outward, and not a face
        // normal any more.
        let mut mesh = welded_cube();
        recompute_normals(&mut mesh, None, NormalMode::Smooth);
        for (n, p) in mesh.normals.iter().zip(&mesh.positions) {
            assert!((length(*n) - 1.0).abs() < 1e-5, "{n:?}");
            let dot = n[0] * p[0] + n[1] * p[1] + n[2] * p[2];
            assert!(dot > 0.0, "outward {n:?} at {p:?}");
            assert!(n.iter().all(|x| x.abs() > 0.1), "not a face normal: {n:?}");
        }
    }

    /// Octahedron: every vertex joins four congruent triangles, so the
    /// area-weighted average is exactly the radial direction.
    fn octahedron() -> crate::MeshData {
        let positions = vec![
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        // CCW seen from outside.
        let indices = vec![
            0, 2, 4, 2, 1, 4, 1, 3, 4, 3, 0, 4, 2, 0, 5, 1, 2, 5, 3, 1, 5, 0, 3, 5,
        ];
        crate::MeshData {
            normals: vec![[0.0, 1.0, 0.0]; positions.len()],
            uvs: vec![[0.0; 2]; positions.len()],
            positions,
            indices,
        }
    }

    #[test]
    fn octahedron_smooth_is_exactly_radial() {
        let mut mesh = octahedron();
        recompute_normals(&mut mesh, None, NormalMode::Smooth);
        for (n, p) in mesh.normals.iter().zip(&mesh.positions) {
            // `f32::signum` keeps +1 on zero axes; the radial direction is
            // the signed unit axis instead.
            let radial = p.map(|x| {
                if x > 0.0 {
                    1.0
                } else if x < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            });
            for axis in 0..3 {
                assert!((n[axis] - radial[axis]).abs() < 1e-6, "{n:?} vs {radial:?}");
            }
        }
    }

    #[test]
    fn cube_auto_smooth_thirty_is_flat_and_hundred_is_smooth() {
        let mut flat = welded_cube();
        recompute_normals(&mut flat, None, NormalMode::Flat);
        let mut sharp = welded_cube();
        recompute_normals(
            &mut sharp,
            None,
            NormalMode::AutoSmooth {
                angle_degrees: 30.0,
            },
        );
        // Cube face pairs meet at 90°, so a 30° threshold splits every edge.
        assert_eq!(distinct_normals(&sharp), distinct_normals(&flat));
        let mut smooth = welded_cube();
        recompute_normals(&mut smooth, None, NormalMode::Smooth);
        let mut round = welded_cube();
        recompute_normals(
            &mut round,
            None,
            NormalMode::AutoSmooth {
                angle_degrees: 100.0,
            },
        );
        // 100° covers the 90° corners: one vertex per position again.
        assert_eq!(round.vertex_count(), smooth.vertex_count());
        let paired = |mesh: &crate::MeshData| {
            let mut rows: Vec<([i32; 3], [i32; 3])> = mesh
                .normals
                .iter()
                .zip(&mesh.positions)
                .map(|(n, p)| {
                    let q = |v: &[f32; 3]| v.map(|x| (x * 10_000.0).round() as i32);
                    (q(p), q(n))
                })
                .collect();
            rows.sort_unstable();
            rows
        };
        assert_eq!(paired(&round), paired(&smooth));
    }

    /// Open cylinder around +Y with shared rim vertices: `segments` side
    /// quads plus two triangle-fan caps. Positions are on the unit circle.
    fn cylinder(segments: usize) -> crate::MeshData {
        let mut positions = Vec::new();
        for i in 0..segments {
            let angle = std::f32::consts::TAU * i as f32 / segments as f32;
            positions.push([angle.cos(), -0.5, angle.sin()]);
            positions.push([angle.cos(), 0.5, angle.sin()]);
        }
        positions.push([0.0, -0.5, 0.0]);
        positions.push([0.0, 0.5, 0.0]);
        let (bottom, top) = (2 * segments as u32, 2 * segments as u32 + 1);
        let mut indices = Vec::new();
        for i in 0..segments as u32 {
            let j = (i + 1) % segments as u32;
            let (b0, t0) = (2 * i, 2 * i + 1);
            let (b1, t1) = (2 * j, 2 * j + 1);
            // Side walls face outward (CCW seen from outside).
            indices.extend([b0, t1, b1, b0, t0, t1]);
            // Bottom cap faces -Y, top cap +Y.
            indices.extend([bottom, b0, b1]);
            indices.extend([top, t1, t0]);
        }
        crate::MeshData {
            normals: vec![[0.0, 1.0, 0.0]; positions.len()],
            uvs: vec![[0.0; 2]; positions.len()],
            positions,
            indices,
        }
    }

    #[test]
    fn cylinder_auto_smooth_keeps_sides_smooth_and_caps_hard() {
        let mut mesh = cylinder(16);
        recompute_normals(
            &mut mesh,
            None,
            NormalMode::AutoSmooth {
                angle_degrees: 30.0,
            },
        );
        mesh.validate().expect("cylinder split stays valid");
        // Every face keeps its own corners; walk triangles and classify.
        for tri in mesh.indices.chunks_exact(TRIANGLE_VERTS) {
            let n = mesh.normals[tri[0] as usize];
            let radial = n[1].abs() < 1e-4;
            if radial {
                // Side: normal is horizontal and unit.
                assert!((n[0] * n[0] + n[2] * n[2] - 1.0).abs() < 1e-4, "{n:?}");
            } else {
                // Cap: exactly ±Y, hard against the side.
                assert!(
                    (n[1].abs() - 1.0).abs() < 1e-4 && n[0].abs() < 1e-4,
                    "{n:?}"
                );
            }
        }
        // Rim vertices are shared by side and cap before the split, so the
        // rebuilt mesh must have more vertices than the source.
        assert!(mesh.vertex_count() > cylinder(16).vertex_count());
    }

    #[test]
    fn cylinder_smooth_averages_rim() {
        let mut mesh = cylinder(16);
        recompute_normals(&mut mesh, None, NormalMode::Smooth);
        // The shared rim vertex gets a normal with both radial and cap parts.
        assert!(
            mesh.normals
                .iter()
                .any(|n| n[1].abs() > 0.1 && (n[0] * n[0] + n[2] * n[2]).sqrt() > 0.1),
            "smooth rim blends side and cap"
        );
    }

    #[test]
    fn auto_smooth_angle_boundaries_weld_or_split() {
        let count = |angle_degrees: f32| {
            let mut mesh = welded_cube();
            recompute_normals(&mut mesh, None, NormalMode::AutoSmooth { angle_degrees });
            mesh.validate().expect("boundary split stays valid");
            for n in &mesh.normals {
                assert!((length(*n) - 1.0).abs() < 1e-5, "{angle_degrees}: {n:?}");
            }
            mesh.vertex_count()
        };
        // 0° keeps only coplanar pairs: one group per face meeting a corner.
        assert_eq!(count(0.0), 24);
        // 180° welds everything at a position.
        assert_eq!(count(180.0), 8);
        // Non-finite and out-of-range angles clamp to 0°/180°.
        assert_eq!(count(f32::NAN), 24);
        assert_eq!(count(f32::INFINITY), 24);
        assert_eq!(count(-45.0), 24);
        assert_eq!(count(360.0), 8);
    }

    #[test]
    fn degenerate_spike_does_not_bridge_smoothing_groups() {
        // Face A (normal -Y) and face B (normal -Z) meet at vertex 0; the
        // collinear triangle D shares an edge with both. Welding through D
        // would merge A and B into one averaged group.
        let mut mesh = crate::MeshData {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [-2.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 5],
            uvs: vec![[0.0; 2]; 5],
            indices: vec![0, 1, 2, 0, 3, 4, 0, 1, 3],
        };
        recompute_normals(
            &mut mesh,
            None,
            NormalMode::AutoSmooth {
                angle_degrees: 180.0,
            },
        );
        mesh.validate().expect("spike split stays valid");
        let at_origin: Vec<[f32; 3]> = mesh
            .normals
            .iter()
            .zip(&mesh.positions)
            .filter(|(_, p)| **p == [0.0, 0.0, 0.0])
            .map(|(n, _)| *n)
            .collect();
        assert_eq!(at_origin.len(), 3, "A, B and the degenerate D stay apart");
        assert!(
            at_origin.iter().all(|n| (length(*n) - 1.0).abs() < 1e-5),
            "{at_origin:?}"
        );
        let averaged = glam::Vec3::new(0.0, -1.0, -1.0).normalize().to_array();
        assert!(
            !at_origin
                .iter()
                .any(|n| { (0..3).all(|axis| (n[axis] - averaged[axis]).abs() < 1e-5) }),
            "A and B must not be averaged through D: {at_origin:?}"
        );
    }

    #[test]
    fn non_manifold_edge_splits_without_panic() {
        // Three triangles share edge 0-1 (a book spine).
        let mut mesh = crate::MeshData {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, -1.0, 0.0],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 5],
            uvs: vec![[0.0; 2]; 5],
            indices: vec![0, 1, 2, 0, 1, 3, 0, 1, 4],
        };
        recompute_normals(
            &mut mesh,
            None,
            NormalMode::AutoSmooth {
                angle_degrees: 180.0,
            },
        );
        mesh.validate().expect("non-manifold split stays valid");
        assert_eq!(mesh.vertex_count(), 5, "both spine corners weld");
        for n in &mesh.normals {
            assert!((length(*n) - 1.0).abs() < 1e-5, "{n:?}");
        }
    }

    #[test]
    fn auto_smooth_output_order_is_deterministic() {
        let mut first = cylinder(16);
        let mut second = cylinder(16);
        let mode = NormalMode::AutoSmooth {
            angle_degrees: 30.0,
        };
        recompute_normals(&mut first, None, mode);
        recompute_normals(&mut second, None, mode);
        assert_eq!(first.positions, second.positions);
        assert_eq!(first.normals, second.normals);
        assert_eq!(first.uvs, second.uvs);
        assert_eq!(first.indices, second.indices);
    }

    #[test]
    fn degenerate_faces_normalize_the_stored_normal() {
        let mut mesh = crate::MeshData {
            positions: vec![[1.0, 1.0, 1.0]; 3],
            // A non-unit stored direction must come out unit.
            normals: vec![[0.0, 2.0, 0.0]; 3],
            uvs: vec![[0.0; 2]; 3],
            indices: vec![0, 1, 2],
        };
        recompute_normals(&mut mesh, None, NormalMode::Flat);
        assert_eq!(mesh.normals, vec![[0.0, 1.0, 0.0]; 3]);
        mesh.normals = vec![[f32::NAN, 0.0, 0.0]; 3];
        recompute_normals(&mut mesh, None, NormalMode::Flat);
        assert_eq!(mesh.normals, vec![[0.0, 1.0, 0.0]; 3]);
    }

    #[test]
    fn degenerate_triangles_keep_finite_unit_normals() {
        // Collinear triangle next to a valid one, sharing vertex 0.
        let mut mesh = crate::MeshData {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [2.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 4],
            uvs: vec![[0.0; 2]; 4],
            indices: vec![0, 1, 2, 0, 3, 1],
        };
        for mode in [
            NormalMode::Flat,
            NormalMode::AutoSmooth {
                angle_degrees: 30.0,
            },
            NormalMode::AutoSmooth {
                angle_degrees: 100.0,
            },
        ] {
            let mut split = mesh.clone();
            recompute_normals(&mut split, None, mode);
            split.validate().expect("degenerate split stays valid");
            for n in &split.normals {
                assert!(n.iter().all(|x| x.is_finite()), "{mode:?}: {n:?}");
                assert!((length(*n) - 1.0).abs() < 1e-5, "{mode:?}: {n:?}");
            }
        }
        // Fully degenerate soup: the stored normal is the fallback source.
        mesh.positions = vec![[1.0, 1.0, 1.0]; 3];
        mesh.indices = vec![0, 1, 2];
        let mut all_degenerate = mesh;
        recompute_normals(&mut all_degenerate, None, NormalMode::Flat);
        assert_eq!(all_degenerate.normals, vec![[0.0, 1.0, 0.0]; 3]);
    }

    #[test]
    fn gated_bridge_defers_over_budget_before_allocating() {
        let mesh = crate::MeshData::unit_box(); // 12 triangles.
        let tight = crate::RefitBudget::new(crate::Millis::new(2), 11);
        let denial = to_physics_arrays_gated(&mesh, &tight)
            .expect_err("12 tris over an 11-tri budget defers");
        assert_eq!(denial.tris, 12);
        assert_eq!(denial.max_tris, 11);
        assert_eq!(denial.decision(), crate::RefitDecision::Defer);
        let roomy = crate::RefitBudget::new(crate::Millis::new(2), 12);
        let (verts, tris) = to_physics_arrays_gated(&mesh, &roomy).expect("exact fit rebuilds");
        assert_eq!(verts.len(), mesh.vertex_count());
        assert_eq!(tris.len(), mesh.triangle_count());
    }

    #[test]
    fn physics_arrays_roundtrip_counts() {
        let mesh = crate::MeshData::unit_box();
        let (verts, tris) = to_physics_arrays(&mesh);
        assert_eq!(verts.len(), mesh.vertex_count());
        assert_eq!(tris.len(), mesh.triangle_count());
    }
}
