//! Vertex-splitting normal modes: flat face normals and angle-limited
//! auto-smoothing.
//!
//! Groups triangle corners that may share a shading normal, then rebuilds one
//! vertex per group (position and uv copied from the source corner, normal
//! averaged area-weighted over the group's faces). Called by
//! [`super::recompute_normals`]; the smooth and imported rules live there.

use std::collections::HashMap;

use super::{FALLBACK_NORMAL, NormalMode, cross, length};
use crate::mesh_data::{TRIANGLE_VERTS, VEC3_COMPONENTS};

/// Corners per triangle (the flat index stride).
const CORNERS: usize = TRIANGLE_VERTS;
/// Cosine slack so exactly coplanar faces still count as smooth.
const ANGLE_COS_EPSILON: f32 = 1e-6;
/// Upper bound of the auto-smooth angle: at 180° every edge smooths.
const MAX_ANGLE_DEGREES: f32 = 180.0;

/// Rebuild `mesh` with one vertex per smoothing group.
///
/// A group is a set of triangle corners at the same source vertex that share
/// a normal: each corner alone for [`NormalMode::Flat`], corners connected
/// through sufficiently flat edges for [`NormalMode::AutoSmooth`]. The group
/// normal is the normalized sum of its face normals (area weighted); a group
/// without a usable face normal keeps the source vertex normal, else
/// [`FALLBACK_NORMAL`]. Unreferenced vertices are dropped.
pub(super) fn split_normals(mesh: &crate::MeshData, mode: NormalMode) -> crate::MeshData {
    let face_normals = face_normals(mesh);
    let corner_group = smoothing_groups(mesh, &face_normals, mode);
    build_split(mesh, &face_normals, &corner_group)
}

/// Unnormalized face normals (`(b-a)×(c-a)`), zero for degenerate or
/// out-of-range triangles.
fn face_normals(mesh: &crate::MeshData) -> Vec<[f32; 3]> {
    mesh.indices
        .chunks_exact(TRIANGLE_VERTS)
        .map(|tri| {
            let (Some(&pa), Some(&pb), Some(&pc)) = (
                mesh.positions.get(tri[0] as usize),
                mesh.positions.get(tri[1] as usize),
                mesh.positions.get(tri[2] as usize),
            ) else {
                return [0.0; VEC3_COMPONENTS];
            };
            cross(sub(pb, pa), sub(pc, pa))
        })
        .collect()
}

/// Group id per triangle corner: corner index for flat shading, a
/// disjoint-set root for auto-smoothing.
fn smoothing_groups(
    mesh: &crate::MeshData,
    face_normals: &[[f32; 3]],
    mode: NormalMode,
) -> Vec<u32> {
    match mode {
        NormalMode::AutoSmooth { angle_degrees } => {
            auto_smooth_groups(mesh, face_normals, angle_degrees)
        }
        // Flat: every corner is its own group. Smooth/Imported never reach
        // the split path; mapping corners keeps this total.
        NormalMode::Flat | NormalMode::Smooth | NormalMode::Imported => {
            (0..mesh.indices.len() as u32).collect()
        }
    }
}

/// One corner pair of a face across an edge: the face and the corner ids of
/// the edge's lower and higher vertex.
struct EdgeFace {
    /// Triangle index.
    face: u32,
    /// Corner id at the edge's lower vertex index.
    corner_lo: u32,
    /// Corner id at the edge's higher vertex index.
    corner_hi: u32,
}

/// Corners welded across every edge whose face pair is within the angle.
fn auto_smooth_groups(
    mesh: &crate::MeshData,
    face_normals: &[[f32; 3]],
    angle_degrees: f32,
) -> Vec<u32> {
    let corner_count = mesh.indices.len();
    let mut sets = CornerSets::new(corner_count);
    let mut edges: HashMap<(u32, u32), Vec<EdgeFace>> = HashMap::new();
    for face in 0..corner_count / CORNERS {
        for k in 0..CORNERS {
            let a = mesh.indices[CORNERS * face + k];
            let b = mesh.indices[CORNERS * face + (k + 1) % CORNERS];
            let (lo, hi, corner_a, corner_b) = if a <= b {
                (a, b, CORNERS * face + k, CORNERS * face + (k + 1) % CORNERS)
            } else {
                (b, a, CORNERS * face + (k + 1) % CORNERS, CORNERS * face + k)
            };
            edges.entry((lo, hi)).or_default().push(EdgeFace {
                face: face as u32,
                corner_lo: corner_a as u32,
                corner_hi: corner_b as u32,
            });
        }
    }
    let cos_limit = angle_cosine(angle_degrees);
    for adjacent in edges.values() {
        for (i, first) in adjacent.iter().enumerate() {
            for second in &adjacent[i + 1..] {
                if smoothable(
                    face_normals[first.face as usize],
                    face_normals[second.face as usize],
                    cos_limit,
                ) {
                    sets.union(first.corner_lo as usize, second.corner_lo as usize);
                    sets.union(first.corner_hi as usize, second.corner_hi as usize);
                }
            }
        }
    }
    (0..corner_count)
        .map(|corner| sets.find(corner) as u32)
        .collect()
}

/// Cosine of a clamped auto-smooth angle; non-finite input reads as `0°`.
fn angle_cosine(angle_degrees: f32) -> f32 {
    let angle = if angle_degrees.is_finite() {
        angle_degrees.clamp(0.0, MAX_ANGLE_DEGREES)
    } else {
        0.0
    };
    angle.to_radians().cos()
}

/// Whether two face normals may share a smoothing group.
///
/// A degenerate face (zero normal) never smooths: it contributes no
/// direction, and welding it to two faces that differ would merge their
/// groups through it (a spike bridging a sharp seam). It keeps its own
/// group instead, resolved from the stored normal or [`FALLBACK_NORMAL`].
fn smoothable(a: [f32; 3], b: [f32; 3], cos_limit: f32) -> bool {
    let (la, lb) = (length(a), length(b));
    if la <= f32::EPSILON || lb <= f32::EPSILON {
        return false;
    }
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    dot / (la * lb) + ANGLE_COS_EPSILON >= cos_limit
}

/// Materializes one vertex per corner group and rewires the index list.
fn build_split(
    mesh: &crate::MeshData,
    face_normals: &[[f32; 3]],
    corner_group: &[u32],
) -> crate::MeshData {
    let mut out = crate::MeshData::default();
    let mut group_vertex: HashMap<u32, u32> = HashMap::new();
    let mut accum: Vec<[f32; VEC3_COMPONENTS]> = Vec::new();
    let mut sources: Vec<u32> = Vec::new();
    let mut indices = Vec::with_capacity(corner_group.len());
    for (corner, &group) in corner_group.iter().enumerate() {
        let source = mesh.indices[corner];
        let vertex = *group_vertex.entry(group).or_insert_with(|| {
            let id = out.positions.len() as u32;
            out.positions.push(
                mesh.positions
                    .get(source as usize)
                    .copied()
                    .unwrap_or([0.0; VEC3_COMPONENTS]),
            );
            out.uvs
                .push(mesh.uvs.get(source as usize).copied().unwrap_or([0.0; 2]));
            accum.push([0.0; VEC3_COMPONENTS]);
            sources.push(source);
            id
        });
        indices.push(vertex);
        let face_normal = face_normals
            .get(corner / CORNERS)
            .copied()
            .unwrap_or([0.0; VEC3_COMPONENTS]);
        let sum = &mut accum[vertex as usize];
        for axis in 0..VEC3_COMPONENTS {
            sum[axis] += face_normal[axis];
        }
    }
    out.normals = accum
        .iter()
        .zip(&sources)
        .map(|(&sum, &source)| resolve_normal(sum, mesh.normals.get(source as usize).copied()))
        .collect();
    out.indices = indices;
    out
}

/// Normalize an accumulated face-normal sum; degenerate sums keep `stored`
/// (normalized) when it is a usable direction, else [`FALLBACK_NORMAL`].
/// The result is always unit length or zero-free, matching the
/// [`crate::MeshData`] normal invariant.
fn resolve_normal(sum: [f32; 3], stored: Option<[f32; 3]>) -> [f32; 3] {
    let len = length(sum);
    if len > f32::EPSILON {
        return [sum[0] / len, sum[1] / len, sum[2] / len];
    }
    match stored {
        Some(n) if length(n) > f32::EPSILON && n.iter().all(|x| x.is_finite()) => {
            let len = length(n);
            [n[0] / len, n[1] / len, n[2] / len]
        }
        _ => FALLBACK_NORMAL,
    }
}

/// `a - b`.
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Disjoint-set over triangle corners (path halving, union by rank).
struct CornerSets {
    /// Parent per corner; a root points to itself.
    parent: Vec<usize>,
    /// Tree depth bound per root.
    rank: Vec<u8>,
}

impl CornerSets {
    /// `n` singleton sets.
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    /// Root of `x`, compressing the path on the way.
    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    /// Joins the sets of `a` and `b`.
    fn union(&mut self, a: usize, b: usize) {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        if self.rank[ra] < self.rank[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        if self.rank[ra] == self.rank[rb] {
            self.rank[ra] += 1;
        }
    }
}
