//! Surface-contact narrowphase for deformables: vertex-triangle and
//! edge-edge pairs over the collision faces.

use glam::Vec3;
use rustc_hash::FxHashSet;

use super::geometry::{
    CellGrid, closest_point_triangle, closest_segment_segment, edge_points, edge_radius,
    edges_related, flat_index, flat_pair, within,
};
use super::{CONTACT_MARGIN, ContactKey, FlatParticle, MAX_SIDE, ParticleRef, SoftContact};
use crate::AvbdEngine;
use ornis_physics_core::constants::NEAR_ZERO;

/// The three edges of a triangle (mean degree, named for the extent average).
const TRIANGLE_EDGES: f32 = 3.0;

impl AvbdEngine {
    /// Hash of the collision faces, with a cell size matched to their extent.
    // qual:allow(iosp) reason: "one pass builds the face list and its hash; the cell size needs the mean edge length of the same pass"
    fn triangle_grid(&self, max_radius: f32) -> (CellGrid, Vec<[ParticleRef; MAX_SIDE]>) {
        let margin = max_radius + CONTACT_MARGIN;
        let mut tris = Vec::new();
        let mut extent = 0.0f32;
        for (bi, body) in self.deformables.iter().enumerate() {
            for face in &body.faces {
                let refs = face.map(|v| ParticleRef {
                    body: bi as u32,
                    particle: v,
                });
                let p = refs.map(|r| body.positions[r.particle as usize]);
                extent += (p[0] - p[1]).length() + (p[1] - p[2]).length() + (p[2] - p[0]).length();
                tris.push(refs);
            }
        }
        let mean_edge = extent / (TRIANGLE_EDGES * tris.len().max(1) as f32);
        let mut grid = CellGrid::new((2.0 * max_radius).max(mean_edge));
        for (id, refs) in tris.iter().enumerate() {
            let p = refs.map(|r| self.deformables[r.body as usize].positions[r.particle as usize]);
            let lo = p[0].min(p[1]).min(p[2]) - Vec3::splat(margin);
            let hi = p[0].max(p[1]).max(p[2]) + Vec3::splat(margin);
            grid.insert(id as u32, lo, hi);
        }
        (grid, tris)
    }

    /// Vertex-triangle contacts within the vertex contact radius.
    // qual:allow(iosp) reason: "candidate filter, exact closest point and record construction are one narrowphase step"
    pub(super) fn generate_vertex_triangles(
        &self,
        flat: &[FlatParticle],
        adjacent: &FxHashSet<(u32, u32)>,
        max_radius: f32,
        out: &mut Vec<SoftContact>,
    ) {
        let base = &self.deform_base;
        let (grid, tris) = self.triangle_grid(max_radius);
        let mut candidates: Vec<u32> = Vec::new();
        for (i, pi) in flat.iter().enumerate() {
            if pi.radius <= 0.0 || !pi.pos.is_finite() {
                continue;
            }
            let reach = pi.radius + CONTACT_MARGIN;
            candidates.clear();
            grid.query(
                pi.pos - Vec3::splat(reach),
                pi.pos + Vec3::splat(reach),
                &mut candidates,
            );
            candidates.sort_unstable();
            candidates.dedup();
            for &id in &candidates {
                let tri = tris[id as usize];
                if tri.iter().any(|t| {
                    *t == pi.r
                        || adjacent.contains(&flat_pair(i as u32, flat_index(base, *t) as u32))
                }) {
                    continue;
                }
                let p = tri.map(|t| flat[flat_index(base, t)].pos);
                let (q, w) = closest_point_triangle(pi.pos, p[0], p[1], p[2]);
                let d = pi.pos - q;
                let dist = d.length();
                if !within(dist, pi.radius + CONTACT_MARGIN) {
                    continue;
                }
                let n = if dist > NEAR_ZERO {
                    d / dist
                } else {
                    (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::X)
                };
                let mut sorted = tri;
                sorted.sort_unstable();
                let friction = tri
                    .iter()
                    .map(|t| flat[flat_index(base, *t)].friction)
                    .fold(pi.friction, f32::max);
                out.push(
                    SoftContact::new(
                        ContactKey::VertexTriangle(pi.r, sorted),
                        n,
                        pi.radius,
                        [friction; 2],
                    )
                    .with_a(&[(pi.r, 1.0)])
                    .with_b(&[(tri[0], w[0]), (tri[1], w[1]), (tri[2], w[2])])
                    .with_gap(dist - pi.radius),
                );
            }
        }
    }

    /// Unique edges of the collision faces, sorted.
    fn edge_list(&self) -> Vec<[ParticleRef; 2]> {
        let mut set: FxHashSet<[ParticleRef; 2]> = FxHashSet::default();
        for (bi, body) in self.deformables.iter().enumerate() {
            for face in &body.faces {
                for (a, b) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
                    let (a, b) = (a.min(b), a.max(b));
                    set.insert([
                        ParticleRef {
                            body: bi as u32,
                            particle: a,
                        },
                        ParticleRef {
                            body: bi as u32,
                            particle: b,
                        },
                    ]);
                }
            }
        }
        let mut edges: Vec<_> = set.into_iter().collect();
        edges.sort_unstable();
        edges
    }

    /// Edge-edge contacts within the summed edge contact radii.
    // qual:allow(iosp) reason: "the edge hash and its query share one candidate stream; the exact test owns the branch"
    pub(super) fn generate_edge_edges(
        &self,
        flat: &[FlatParticle],
        adjacent: &FxHashSet<(u32, u32)>,
        max_radius: f32,
        out: &mut Vec<SoftContact>,
    ) {
        let edges = self.edge_list();
        if edges.is_empty() {
            return;
        }
        let grid = self.edge_grid(&edges, flat, max_radius);
        let margin = max_radius + CONTACT_MARGIN;
        let mut candidates: Vec<u32> = Vec::new();
        for (i, e) in edges.iter().enumerate() {
            let p = edge_points(flat, &self.deform_base, e);
            candidates.clear();
            grid.query(
                p[0].min(p[1]) - Vec3::splat(margin),
                p[0].max(p[1]) + Vec3::splat(margin),
                &mut candidates,
            );
            candidates.sort_unstable();
            candidates.dedup();
            for &j in &candidates {
                let j = j as usize;
                if j > i
                    && let Some(contact) = self.edge_contact(&edges, i, j, flat, adjacent)
                {
                    out.push(contact);
                }
            }
        }
    }

    /// Hash of the edge bounding boxes, with a cell size matched to their
    /// mean length.
    // qual:allow(iosp) reason: "cell size from the mean length, then one insert per edge - the two passes are the same statistic"
    fn edge_grid(
        &self,
        edges: &[[ParticleRef; 2]],
        flat: &[FlatParticle],
        max_radius: f32,
    ) -> CellGrid {
        let base = &self.deform_base;
        let mean_len = edges
            .iter()
            .map(|e| {
                let p = edge_points(flat, base, e);
                (p[0] - p[1]).length()
            })
            .sum::<f32>()
            / edges.len() as f32;
        let margin = max_radius + CONTACT_MARGIN;
        let mut grid = CellGrid::new((2.0 * max_radius).max(mean_len));
        for (i, e) in edges.iter().enumerate() {
            let p = edge_points(flat, base, e);
            grid.insert(
                i as u32,
                p[0].min(p[1]) - Vec3::splat(margin),
                p[0].max(p[1]) + Vec3::splat(margin),
            );
        }
        grid
    }

    /// One edge-edge contact, if the pair is close enough and unrelated.
    fn edge_contact(
        &self,
        edges: &[[ParticleRef; 2]],
        i: usize,
        j: usize,
        flat: &[FlatParticle],
        adjacent: &FxHashSet<(u32, u32)>,
    ) -> Option<SoftContact> {
        let base = &self.deform_base;
        let (e, f) = (edges[i], edges[j]);
        if edges_related(base, adjacent, &e, &f) {
            return None;
        }
        let (p, q) = (edge_points(flat, base, &e), edge_points(flat, base, &f));
        let (c1, c2, s, t) = closest_segment_segment(p[0], p[1], q[0], q[1]);
        let target = edge_radius(flat, base, &e) + edge_radius(flat, base, &f);
        let d = c1 - c2;
        let dist = d.length();
        if !within(dist, target + CONTACT_MARGIN) {
            return None;
        }
        let n = if dist > NEAR_ZERO {
            d / dist
        } else {
            (p[1] - p[0]).cross(q[1] - q[0]).normalize_or(Vec3::X)
        };
        let friction = e
            .iter()
            .chain(f.iter())
            .map(|r| flat[flat_index(base, *r)].friction)
            .fold(0.0f32, f32::max);
        let (mut ka, mut kb) = (e, f);
        ka.sort_unstable();
        kb.sort_unstable();
        if kb < ka {
            std::mem::swap(&mut ka, &mut kb);
        }
        Some(
            SoftContact::new(ContactKey::EdgeEdge(ka, kb), n, target, [friction; 2])
                .with_a(&[(e[0], 1.0 - s), (e[1], s)])
                .with_b(&[(f[0], 1.0 - t), (f[1], t)])
                .with_gap(dist - target),
        )
    }
}
