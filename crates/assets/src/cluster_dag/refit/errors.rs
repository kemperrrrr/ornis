//! Posed LOD errors of a cluster DAG (#385): the simplification error
//! of every group recomputed against the posed geometry, so LOD
//! selection can follow a pose instead of the bind pose.
//!
//! A group's bind error is the largest distance its simplification
//! moved the surface by (see the build's `reduce`). The posed error
//! is the same quantity in posed space: with every source vertex
//! skinned by the one palette (normalized blending, the runtime's
//! contract — see the module docs of [`super`]), it is the largest
//! distance from a posed member vertex to the posed surface the
//! group simplified into (the produced clusters' triangles). Every
//! member carries its group's posed error as its parent error, and
//! the produced clusters carry it as their own, mirroring the bind
//! records; level-0 own errors stay `0.0` and roots keep an infinite
//! parent error. The spheres are the posed bounds: own from the
//! cluster's posed sphere, the parent sphere the enclosing sphere of
//! the members' posed spheres.
//!
//! Groups are identified by their bind parent sphere, which the
//! build copies verbatim to every member and produced cluster;
//! groups the bits cannot separate (their members would not all
//! predate the produced clusters) fail closed with [`None`].
//! [`None`] when the pose inputs fail closed (the conditions of
//! [`ClusterDag::posed_spheres`](crate::cluster_dag::ClusterDag::posed_spheres))
//! or a group's posed distance
//! overflows to a non-finite value.

use std::collections::BTreeMap;
use std::ops::Range;

use super::{JointMatrix, enclose, finite, padded, transform, usable_sum};
use crate::cluster_dag::{BvhChildren, ClusterDag, ClusterLod, DagSkin, LodSphere};

/// A bind sphere's identity for grouping: its exact words (the build
/// copies one sphere's values to every member and produced cluster).
type SphereKey = ([u32; 3], u32, u32);

fn sphere_key(sphere: &LodSphere) -> SphereKey {
    (
        sphere.center.map(f32::to_bits),
        sphere.radius.to_bits(),
        sphere.error.to_bits(),
    )
}

/// Every position posed by normalized blending over `palette` (the
/// runtime's skinning stage, see [`super`]); [`None`] when the lanes
/// fail closed (see [`ClusterDag::posed_spheres`](crate::cluster_dag::ClusterDag::posed_spheres)).
pub(crate) fn skin_positions(
    positions: &[[f32; 3]],
    skin: &DagSkin<'_>,
    palette: &[JointMatrix],
) -> Option<Vec<[f32; 3]>> {
    if !skin.valid(positions.len()) {
        return None;
    }
    let mut posed = Vec::with_capacity(positions.len());
    for (position, (&joints, &weights)) in positions
        .iter()
        .zip(skin.joints.iter().zip(skin.weights.iter()))
    {
        if !position.iter().all(|lane| lane.is_finite()) {
            return None;
        }
        let sum = usable_sum(&weights)?;
        let mut point = [0.0, 0.0, 0.0];
        for (&weight, &joint) in weights.iter().zip(&joints) {
            if weight > 0.0 {
                let matrix = palette.get(joint as usize)?;
                if !finite(matrix) {
                    return None;
                }
                let scale = weight / sum;
                let turned = transform(matrix, *position);
                for (slot, lane) in point.iter_mut().zip(&turned) {
                    *slot += scale * lane;
                }
            }
        }
        if !point.iter().all(|lane| lane.is_finite()) {
            return None;
        }
        posed.push(point);
    }
    Some(posed)
}

/// The dot product of two points.
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.iter().zip(&b).map(|(x, y)| x * y).sum()
}

/// The cross product of two points.
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The distance between two points.
fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    let delta = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    dot(delta, delta).sqrt()
}

/// The distance from `point` to the triangle `a, b, c`: the
/// perpendicular distance when the projection falls inside the
/// triangle, else the closest edge.
fn triangle_distance(point: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    // The distance from `point` to the closest point of a segment.
    let segment_distance = |from: &[f32], to: &[f32]| {
        let edge = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let to_point = [point[0] - from[0], point[1] - from[1], point[2] - from[2]];
        let length_sq = dot(edge, edge);
        let at = if length_sq > 0.0 {
            (dot(to_point, edge) / length_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let closest = [
            from[0] + at * edge[0],
            from[1] + at * edge[1],
            from[2] + at * edge[2],
        ];
        apart(point, closest)
    };
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let ap = [point[0] - a[0], point[1] - a[1], point[2] - a[2]];
    let d00 = dot(ab, ab);
    let d01 = dot(ab, ac);
    let d11 = dot(ac, ac);
    let d20 = dot(ap, ab);
    let d21 = dot(ap, ac);
    let denom = d00 * d11 - d01 * d01;
    if denom > 0.0 {
        let v = (d11 * d20 - d01 * d21) / denom;
        let w = (d00 * d21 - d01 * d20) / denom;
        if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
            return dot(ap, cross(ab, ac)).abs() / denom.sqrt();
        }
    }
    segment_distance(&a, &b)
        .min(segment_distance(&b, &c))
        .min(segment_distance(&c, &a))
}

/// The posed triangles of `cluster` (see [`skin_positions`]).
fn posed_triangles(dag: &ClusterDag, cluster: u32, posed: &[[f32; 3]]) -> Vec<[[f32; 3]; 3]> {
    let set = &dag.clusters;
    let meshlet = &set.meshlets[cluster as usize];
    let vertices = set.meshlet_vertices(meshlet);
    let first = meshlet.triangle_offset as usize;
    let past = first + meshlet.triangle_count as usize;
    set.triangles[first..past]
        .iter()
        .map(|&triangle| triangle.map(|local| posed[vertices[local as usize] as usize]))
        .collect()
}

/// The simplification groups of a DAG (see the module docs): the
/// clusters simplified into each bind parent sphere, the clusters
/// each group produced, and level 0's range.
struct PoseGroups {
    /// Clusters simplified into the keyed bind parent sphere.
    members: BTreeMap<SphereKey, Vec<u32>>,
    /// Clusters the keyed group produced.
    produced: BTreeMap<SphereKey, Vec<u32>>,
    /// Level 0's clusters: their own error stays zero.
    level0: Range<u32>,
}

/// The groups of `dag` by exact sphere bits (see the module docs).
fn pose_groups(dag: &ClusterDag) -> Option<PoseGroups> {
    let level0 = dag.clusters.levels.first().cloned()?;
    let mut groups = PoseGroups {
        members: BTreeMap::new(),
        produced: BTreeMap::new(),
        level0,
    };
    for (index, lod) in dag.lods.iter().enumerate() {
        let cluster = u32::try_from(index).ok()?;
        if lod.parent.error.is_finite() {
            groups
                .members
                .entry(sphere_key(&lod.parent))
                .or_default()
                .push(cluster);
        }
        if !groups.level0.contains(&cluster) {
            groups
                .produced
                .entry(sphere_key(&lod.own))
                .or_default()
                .push(cluster);
        }
    }
    // A group's members predate its produced clusters (the build
    // appends them round by round); a violation means two groups
    // share one sphere and merged — fail closed.
    for (key, members) in &groups.members {
        let made = groups.produced.get(key).expect("DIAG produced missing for group");
        let first_made = made.iter().min().copied().expect("DIAG produced empty");
        if members.iter().max().is_some_and(|&last| last >= first_made) {
            panic!("DIAG round order: members={members:?} made={made:?}");
        }
    }
    Some(groups)
}

/// The posed error of every group of `groups` (see the module
/// docs): the group's deviation — the largest distance from a posed
/// member vertex to the nearest posed triangle of the clusters the
/// group produced — accumulated over the members' own errors like
/// the build's `reduce`.
fn posed_group_errors(
    dag: &ClusterDag,
    groups: &PoseGroups,
    posed: &[[f32; 3]],
) -> Option<BTreeMap<SphereKey, f32>> {
    let set = &dag.clusters;
    let mut deviations = BTreeMap::new();
    for (key, group) in &groups.members {
        let made = groups.produced.get(key)?;
        let mut triangles = Vec::new();
        for &cluster in made {
            triangles.extend(posed_triangles(dag, cluster, posed));
        }
        if triangles.is_empty() {
            return None;
        }
        let mut error = 0.0f32;
        for &member in group {
            let meshlet = &set.meshlets[member as usize];
            for &vertex in set.meshlet_vertices(meshlet) {
                let point = posed[vertex as usize];
                let mut nearest = f32::INFINITY;
                for triangle in &triangles {
                    let distance = triangle_distance(point, triangle[0], triangle[1], triangle[2]);
                    nearest = nearest.min(distance);
                }
                error = error.max(nearest);
            }
        }
        if !error.is_finite() {
            return None;
        }
        deviations.insert(*key, error);
    }
    // Accumulate like the build (see `reduce` in `cluster_dag.rs`):
    // a group's error is its deviation over the largest own error
    // its members carry. Groups order by their first produced
    // cluster: a producing group appends its clusters before the
    // groups they later join, so producers total first.
    let mut ordered: Vec<(&SphereKey, &Vec<u32>)> = groups.members.iter().collect();
    ordered.sort_by_key(|(key, _members)| groups.produced[*key].iter().min().copied());
    let mut errors = BTreeMap::new();
    for (key, members) in ordered {
        let mut own = 0.0f32;
        for &member in members {
            if !groups.level0.contains(&member) {
                let producer = sphere_key(&dag.lods[member as usize].own);
                let total = errors.get(&producer).unwrap_or_else(|| {
                    panic!(
                        "DIAG producer missing member={member} producer={producer:?} have={:?}",
                        errors.keys().collect::<Vec<_>>()
                    )
                });
                own = own.max(*total);
            }
        }
        errors.insert(*key, deviations[key] + own);
    }
    Some(errors)
}

impl ClusterDag {
    /// The posed LOD bounds of every cluster, in cluster order: the
    /// bind [`ClusterLod`]s refit under `palette` (see the module
    /// docs) — posed spheres with posed own and parent errors, so a
    /// view's [`draws`](super::super::DagView::draws) cut follows the
    /// pose. [`None`] when the pose inputs fail closed (the
    /// conditions of [`Self::posed_spheres`]) or a group's posed
    /// distance is non-finite.
    #[must_use]
    pub fn posed_lods(
        &self,
        positions: &[[f32; 3]],
        skin: &DagSkin<'_>,
        palette: &[JointMatrix],
    ) -> Option<Vec<ClusterLod>> {
        let spheres = self.posed_spheres(positions, skin, palette)?;
        let posed = skin_positions(positions, skin, palette)?;
        if self.lods.is_empty() {
            return Some(Vec::new());
        }
        let groups = pose_groups(self)?;
        let errors = posed_group_errors(self, &groups, &posed)?;
        let mut out = Vec::with_capacity(spheres.len());
        for (index, lod) in self.lods.iter().enumerate() {
            let cluster = u32::try_from(index).ok()?;
            let sphere = spheres[index];
            let own = LodSphere {
                center: sphere.center,
                radius: sphere.radius,
                error: if groups.level0.contains(&cluster) {
                    0.0
                } else {
                    *errors.get(&sphere_key(&lod.own))?
                },
            };
            let mut parent = own;
            parent.error = f32::INFINITY;
            if !lod.parent.error.is_infinite() {
                let key = sphere_key(&lod.parent);
                let bound = enclose(
                    groups
                        .members
                        .get(&key)?
                        .iter()
                        .map(|&member| spheres[member as usize]),
                );
                parent.center = bound.center;
                parent.radius = bound.radius;
                parent.error = errors[&key];
            }
            out.push(ClusterLod { own, parent });
        }
        Some(out)
    }
}

/// The posed LOD sphere of every BVH node, in node order, from the
/// clusters' posed bounds `posed`: the merge of the subtree's posed
/// parent spheres, bottom-up, mirroring the build (see
/// `BvhNode::lod`), padded like the posed bounds.
pub(crate) fn posed_node_lods(dag: &ClusterDag, posed: &[ClusterLod]) -> Vec<LodSphere> {
    use super::super::reduce::merge;

    let mut lods = vec![LodSphere::default(); dag.bvh.nodes.len()];
    for (index, node) in dag.bvh.nodes.iter().enumerate().rev() {
        let merged = match &node.children {
            BvhChildren::Clusters(range) => merge(
                dag.bvh.clusters[range.start as usize..range.end as usize]
                    .iter()
                    .map(|&cluster| posed[cluster as usize].parent),
            ),
            BvhChildren::Nodes(range) => {
                merge((range.start..range.end).map(|child| lods[child as usize]))
            }
        };
        let grown = padded(super::PosedSphere {
            center: merged.center,
            radius: merged.radius,
        });
        lods[index] = LodSphere {
            center: grown.center,
            radius: grown.radius,
            error: merged.error,
        };
    }
    lods
}
