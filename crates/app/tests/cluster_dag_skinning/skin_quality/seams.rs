//! Raw-edge pairing diagnoses coincident seams without assuming equal skinning.
use std::collections::BTreeMap;

use glam::Vec3;

use super::super::position_key;

type EdgeKey = ([u32; 3], [u32; 3]);

pub(super) struct MeshView<'a> {
    pub raw: &'a [[f32; 3]],
    pub posed: &'a [Vec3],
    pub triangles: &'a [[u32; 3]],
}

#[derive(Clone, Copy)]
struct Edge {
    points: [Vec3; 2],
    primitive: usize,
}

#[derive(Default)]
struct Group {
    forward: Vec<Edge>,
    backward: Vec<Edge>,
}

fn edge_groups(meshes: &[MeshView<'_>]) -> BTreeMap<EdgeKey, Group> {
    let mut groups = BTreeMap::<EdgeKey, Group>::new();
    for (primitive, mesh) in meshes.iter().enumerate() {
        for &[a, b, c] in mesh.triangles {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let from_key = position_key(mesh.raw[from as usize]);
                let to_key = position_key(mesh.raw[to as usize]);
                if from_key == to_key {
                    continue;
                }
                let points = [mesh.posed[from as usize], mesh.posed[to as usize]];
                let (key, edge, forward) = if from_key < to_key {
                    ((from_key, to_key), Edge { points, primitive }, true)
                } else {
                    (
                        (to_key, from_key),
                        Edge {
                            points: [points[1], points[0]],
                            primitive,
                        },
                        false,
                    )
                };
                let group = groups.entry(key).or_default();
                if forward {
                    group.forward.push(edge);
                } else {
                    group.backward.push(edge);
                }
            }
        }
    }
    groups
}

fn gap(a: Edge, b: Edge) -> f32 {
    a.points[0]
        .distance(b.points[0])
        .max(a.points[1].distance(b.points[1]))
}

#[derive(Default, Debug)]
pub(super) struct SeamMetrics {
    pub paired_internal: usize,
    pub paired_material: usize,
    pub gapped_internal: usize,
    pub gapped_material: usize,
    pub max_internal: f32,
    pub max_material: f32,
    pub raw_unmatched: usize,
    pub raw_boundary_delta: usize,
    pub per_material_boundary_delta: usize,
}

fn pair_group(group: &Group, metrics: &mut SeamMetrics) {
    let mut used = vec![false; group.backward.len()];
    for &edge in &group.forward {
        let nearest = group
            .backward
            .iter()
            .enumerate()
            .filter(|(i, _)| !used[*i])
            .min_by(|(_, a), (_, b)| gap(edge, **a).total_cmp(&gap(edge, **b)));
        let Some((index, &opposite)) = nearest else {
            continue;
        };
        used[index] = true;
        let distance = gap(edge, opposite);
        if edge.primitive == opposite.primitive {
            metrics.paired_internal += 1;
            metrics.gapped_internal += usize::from(distance > 1e-4);
            metrics.max_internal = metrics.max_internal.max(distance);
        } else {
            metrics.paired_material += 1;
            metrics.gapped_material += usize::from(distance > 1e-4);
            metrics.max_material = metrics.max_material.max(distance);
        }
    }
    metrics.raw_unmatched += group.forward.len().abs_diff(group.backward.len());
}

fn signed(group: Option<&Group>) -> i64 {
    group.map_or(0, |g| g.forward.len() as i64 - g.backward.len() as i64)
}

fn boundary_delta(
    groups: &BTreeMap<EdgeKey, Group>,
    originals: &BTreeMap<EdgeKey, Group>,
) -> usize {
    let present = groups
        .iter()
        .map(|(key, group)| {
            (signed(Some(group)) - signed(originals.get(key))).unsigned_abs() as usize
        })
        .sum::<usize>();
    let missing = originals
        .iter()
        .filter(|(key, _)| !groups.contains_key(*key))
        .map(|(_, group)| signed(Some(group)).unsigned_abs() as usize)
        .sum::<usize>();
    present + missing
}

pub(super) fn measure(meshes: &[MeshView<'_>], reference: &[MeshView<'_>]) -> SeamMetrics {
    assert_eq!(meshes.len(), reference.len());
    let groups = edge_groups(meshes);
    let originals = edge_groups(reference);
    let mut metrics = SeamMetrics {
        raw_boundary_delta: boundary_delta(&groups, &originals),
        ..SeamMetrics::default()
    };
    for group in groups.values() {
        pair_group(group, &mut metrics);
    }
    for (mesh, source) in meshes.iter().zip(reference) {
        let single = edge_groups(std::slice::from_ref(mesh));
        let original = edge_groups(std::slice::from_ref(source));
        metrics.per_material_boundary_delta += boundary_delta(&single, &original);
    }
    metrics
}

#[test]
fn raw_welded_seam_can_open_under_different_skinning() {
    let raw = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ];
    let posed_a = [Vec3::ZERO, Vec3::X, Vec3::Y, -Vec3::Y];
    let posed_b = [Vec3::Z * 0.25, Vec3::X + Vec3::Z * 0.25, Vec3::Y, -Vec3::Y];
    let a = [[0, 1, 2]];
    let b = [[1, 0, 3]];
    let source = [
        MeshView {
            raw: &raw,
            posed: &posed_a,
            triangles: &a,
        },
        MeshView {
            raw: &raw,
            posed: &posed_a,
            triangles: &b,
        },
    ];
    let cut = [
        MeshView {
            raw: &raw,
            posed: &posed_a,
            triangles: &a,
        },
        MeshView {
            raw: &raw,
            posed: &posed_b,
            triangles: &b,
        },
    ];
    let baseline = measure(&source, &source);
    assert_eq!(baseline.paired_material, 1);
    assert_eq!(baseline.gapped_material, 0);
    let result = measure(&cut, &source);
    assert_eq!(result.paired_material, 1);
    assert_eq!(result.gapped_material, 1);
    assert!((result.max_material - 0.25).abs() < 1e-6);
    assert_eq!(result.raw_boundary_delta, 0);
}
