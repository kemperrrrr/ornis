//! Diagnostic for split, oppositely oriented raw boundary edges.
//!
//! Candidates are occurrence pairs, not certified cracks: raw proximity and
//! interpolation are approximate and coincident geometry may be unrelated.
use glam::Vec3;

use super::seams::{self, Edge, MeshView};

// Fixed object-unit diagnostic tolerances, not robust topology predicates.
const RAW_TOLERANCE: f32 = 1e-5;
const GAP_TOLERANCE: f32 = 1e-4;

#[derive(Default, Debug)]
pub(super) struct JunctionMetrics {
    pub cluster_candidates: usize,
    pub material_candidates: usize,
    pub cluster_gaps: usize,
    pub material_gaps: usize,
    pub max_cluster: f32,
    pub max_material: f32,
}

#[derive(Clone, Copy)]
struct Endpoint {
    position: Vec3,
    edge: usize,
    end: usize,
}

fn coordinate(point: Vec3, axis: usize) -> f32 {
    point.to_array()[axis]
}

fn longest_axis(direction: Vec3) -> usize {
    let v = direction.abs().to_array();
    if v[0] >= v[1] && v[0] >= v[2] {
        0
    } else if v[1] >= v[2] {
        1
    } else {
        2
    }
}

/// Posed separation at a short edge endpoint lying strictly inside a long
/// opposing edge. Both endpoints of the short edge must lie near its line.
fn split_gap(long: Edge, short: Edge, endpoint: usize) -> Option<f32> {
    let direction = long.raw[1] - long.raw[0];
    let short_direction = short.raw[1] - short.raw[0];
    let length2 = direction.length_squared();
    if length2 <= RAW_TOLERANCE * RAW_TOLERANCE || direction.dot(short_direction) >= 0.0 {
        return None;
    }
    let length = length2.sqrt();
    for point in short.raw {
        if (point - long.raw[0]).cross(direction).length() / length > RAW_TOLERANCE {
            return None;
        }
    }
    let t = (short.raw[endpoint] - long.raw[0]).dot(direction) / length2;
    let margin = RAW_TOLERANCE / length;
    if t <= margin || t >= 1.0 - margin {
        return None;
    }
    let on_long = long.points[0].lerp(long.points[1], t);
    Some(on_long.distance(short.points[endpoint]))
}

fn classify(metrics: &mut JunctionMetrics, long: Edge, short: Edge, gap: f32) {
    if long.primitive != short.primitive {
        metrics.material_candidates += 1;
        metrics.material_gaps += usize::from(gap > GAP_TOLERANCE);
        metrics.max_material = metrics.max_material.max(gap);
    } else if long.owner.is_some() && short.owner.is_some() && long.owner != short.owner {
        metrics.cluster_candidates += 1;
        metrics.cluster_gaps += usize::from(gap > GAP_TOLERANCE);
        metrics.max_cluster = metrics.max_cluster.max(gap);
    }
}

pub(super) fn measure(meshes: &[MeshView<'_>]) -> JunctionMetrics {
    let edges = seams::unmatched_edges(meshes);
    let mut sorted: [Vec<Endpoint>; 3] = std::array::from_fn(|_| Vec::new());
    for (edge, record) in edges.iter().enumerate() {
        for end in 0..2 {
            let position = record.raw[end];
            assert!(position.is_finite(), "finite raw positions required");
            for list in &mut sorted {
                list.push(Endpoint {
                    position,
                    edge,
                    end,
                });
            }
        }
    }
    for (axis, list) in sorted.iter_mut().enumerate() {
        list.sort_unstable_by(|a, b| {
            coordinate(a.position, axis).total_cmp(&coordinate(b.position, axis))
        });
    }
    let mut metrics = JunctionMetrics::default();
    for (index, &long) in edges.iter().enumerate() {
        let axis = longest_axis(long.raw[1] - long.raw[0]);
        let a = coordinate(long.raw[0], axis);
        let b = coordinate(long.raw[1], axis);
        let min = a.min(b) - RAW_TOLERANCE;
        let max = a.max(b) + RAW_TOLERANCE;
        let endpoints = &sorted[axis];
        let start = endpoints.partition_point(|p| coordinate(p.position, axis) < min);
        let end = endpoints.partition_point(|p| coordinate(p.position, axis) <= max);
        for candidate in &endpoints[start..end] {
            if candidate.edge == index {
                continue;
            }
            let short = edges[candidate.edge];
            if long.primitive == short.primitive
                && (long.owner.is_none() || short.owner.is_none() || long.owner == short.owner)
            {
                continue;
            }
            if let Some(gap) = split_gap(long, short, candidate.end) {
                classify(&mut metrics, long, short, gap);
            }
        }
    }
    metrics
}

// A research-only level guard. A uniform result is not a seam certificate.
#[derive(Debug, PartialEq, Eq)]
enum MixedDecision {
    Source,
    Uniform,
}

fn mixed_decision(levels: &[usize]) -> MixedDecision {
    if !levels.is_empty() && levels.iter().all(|&level| level == levels[0]) {
        MixedDecision::Uniform
    } else {
        MixedDecision::Source
    }
}

#[test]
fn split_cluster_edge_reports_open_and_closed_pose() {
    let raw = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [2.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
    ];
    let triangles = [[0, 1, 2], [3, 4, 5], [6, 7, 8]];
    let owners = [0, 1, 1];
    let posed: Vec<_> = raw.iter().copied().map(Vec3::from_array).collect();
    let view = MeshView {
        raw: &raw,
        posed: &posed,
        triangles: &triangles,
        owners: Some(&owners),
    };
    let closed = measure(&[view]);
    assert_eq!(closed.cluster_candidates, 2);
    assert_eq!(closed.cluster_gaps, 0);
    // The long edge is coarse; both opposite edges are fine.
    assert_eq!(mixed_decision(&[2, 0, 0]), MixedDecision::Source);
    assert_eq!(mixed_decision(&[0, 0]), MixedDecision::Uniform);
    assert_eq!(mixed_decision(&[]), MixedDecision::Source);
    let mut opened = posed.clone();
    opened[4].z = 0.25;
    opened[6].z = 0.25;
    let result = measure(&[MeshView {
        posed: &opened,
        ..view
    }]);
    assert_eq!(result.cluster_candidates, 2);
    assert_eq!(result.cluster_gaps, 2);
    assert_eq!(mixed_decision(&[2, 0, 0]), MixedDecision::Source);
    assert!((result.max_cluster - 0.25).abs() < 1e-6);
    assert_eq!(result.material_candidates, 0);
}

#[test]
fn line_proximity_orientation_and_material_classification() {
    let long = Edge {
        raw: [Vec3::ZERO, 2.0 * Vec3::X],
        points: [Vec3::ZERO, 2.0 * Vec3::X],
        owner: Some(0),
        primitive: 0,
    };
    let short = Edge {
        raw: [2.0 * Vec3::X, Vec3::X],
        points: [2.0 * Vec3::X, Vec3::X + Vec3::Z],
        primitive: 1,
        ..long
    };
    let mut metrics = JunctionMetrics::default();
    classify(
        &mut metrics,
        long,
        short,
        split_gap(long, short, 1).unwrap(),
    );
    assert_eq!(metrics.material_candidates, 1);
    assert_eq!(metrics.material_gaps, 1);
    assert!((metrics.max_material - 1.0).abs() < 1e-6);
    assert!(split_gap(long, short, 0).is_none());
    let same_direction = Edge {
        raw: [Vec3::X, 2.0 * Vec3::X],
        ..short
    };
    assert!(split_gap(long, same_direction, 0).is_none());
    let crossing = Edge {
        raw: [Vec3::X + Vec3::Y, Vec3::X],
        ..short
    };
    assert!(split_gap(long, crossing, 1).is_none());
}

#[test]
fn indexed_search_matches_exhaustive_candidate_pairs() {
    let raw = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [2.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [2.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0],
    ];
    let posed = raw.map(Vec3::from_array);
    let first = [[0, 1, 2]];
    let second = [[3, 4, 5], [6, 7, 8]];
    let view = MeshView {
        raw: &raw,
        posed: &posed,
        triangles: &first,
        owners: None,
    };
    let meshes = [
        view,
        MeshView {
            triangles: &second,
            ..view
        },
    ];
    let edges = seams::unmatched_edges(&meshes);
    let mut brute = JunctionMetrics::default();
    for (i, &long) in edges.iter().enumerate() {
        for (j, &short) in edges.iter().enumerate() {
            if i == j || long.primitive == short.primitive {
                continue;
            }
            for endpoint in 0..2 {
                if let Some(gap) = split_gap(long, short, endpoint) {
                    classify(&mut brute, long, short, gap);
                }
            }
        }
    }
    let indexed = measure(&meshes);
    assert_eq!(indexed.material_candidates, 2);
    assert_eq!(indexed.material_candidates, brute.material_candidates);
    assert_eq!(indexed.material_gaps, brute.material_gaps);
    assert_eq!(indexed.max_material, brute.max_material);
}
