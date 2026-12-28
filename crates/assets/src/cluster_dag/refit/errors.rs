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
//! the produced clusters carry it as their own — the deviation
//! accumulated over the members' own errors, as the build
//! accumulates; level-0 own errors stay `0.0` and roots keep an
//! infinite parent error. The spheres are the posed bounds: own from the
//! cluster's posed sphere, the parent sphere the enclosing sphere of
//! the members' posed spheres.
//!
//! Groups are the build's simplification groups, told apart by the
//! group ids stored per cluster at build time (sphere bits alone
//! cannot: two groups' parent spheres can coincide bit for bit).
//! [`None`] when the pose inputs fail closed (the conditions of
//! [`ClusterDag::posed_spheres`](crate::cluster_dag::ClusterDag::posed_spheres)),
//! a group's posed distance overflows to a non-finite value, or the
//! stored group ids do not line up with the clusters.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::{JointMatrix, enclose, finite, padded, transform, usable_sum};
use crate::cluster_dag::{BvhChildren, ClusterDag, ClusterLod, DagSkin, LodSphere};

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
pub(crate) fn triangle_distance(point: [f32; 3], a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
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
pub(crate) fn posed_triangles(
    dag: &ClusterDag,
    cluster: u32,
    posed: &[[f32; 3]],
) -> Vec<[[f32; 3]; 3]> {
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
/// clusters each group simplified, the clusters each group
/// produced, and level 0's range.
pub(crate) struct PoseGroups {
    /// Clusters the keyed group simplified (their parent group).
    members: BTreeMap<u32, Vec<u32>>,
    /// Clusters the keyed group produced.
    produced: BTreeMap<u32, Vec<u32>>,
    /// Level 0's clusters: their own error stays zero.
    level0: Range<u32>,
}

/// The groups of `dag` by their stored group ids (see the module
/// docs).
pub(crate) fn pose_groups(dag: &ClusterDag) -> Option<PoseGroups> {
    let level0 = dag.clusters.levels.first().cloned()?;
    if dag.producer.len() != dag.lods.len() || dag.parent_group.len() != dag.lods.len() {
        return None;
    }
    let mut groups = PoseGroups {
        members: BTreeMap::new(),
        produced: BTreeMap::new(),
        level0,
    };
    for (index, &parent_group) in dag.parent_group.iter().enumerate() {
        let cluster = u32::try_from(index).ok()?;
        if parent_group != u32::MAX {
            groups
                .members
                .entry(parent_group)
                .or_default()
                .push(cluster);
        }
        if !groups.level0.contains(&cluster) {
            let producer = dag.producer[index];
            if producer == u32::MAX {
                return None;
            }
            groups.produced.entry(producer).or_default().push(cluster);
        }
    }
    Some(groups)
}

/// The posed error of every group of `groups` (see the module
/// docs): the group's deviation — the largest distance from a posed
/// member vertex to the nearest posed triangle of the clusters the
/// group produced — accumulated over the members' own errors like
/// the build's `reduce`. Groups are totalled in topological order
/// of the producer links, so a producing group always totals
/// before the groups its clusters join; a cycle there (producer
/// ids that never resolve) fails closed.
pub(crate) fn posed_group_errors(
    dag: &ClusterDag,
    groups: &PoseGroups,
    posed: &[[f32; 3]],
) -> Option<BTreeMap<u32, f32>> {
    let set = &dag.clusters;
    // Topological order of the producer links (Kahn): a group is
    // ready once every group that produced one of its members has
    // totalled. `waiting` holds each group's unresolved producers,
    // `depended` the consuming groups per producer.
    let mut waiting: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    let mut depended: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (key, members) in &groups.members {
        let mut deps = BTreeSet::new();
        for &member in members {
            if !groups.level0.contains(&member) {
                deps.insert(dag.producer[member as usize]);
            }
        }
        for &dep in &deps {
            depended.entry(dep).or_default().push(*key);
        }
        waiting.insert(*key, deps);
    }
    let mut ready: BTreeSet<u32> = waiting
        .iter()
        .filter(|(_, deps)| deps.is_empty())
        .map(|(&key, _)| key)
        .collect();
    let mut order = Vec::with_capacity(waiting.len());
    while let Some(key) = ready.iter().next().copied() {
        ready.remove(&key);
        order.push(key);
        if let Some(consumers) = depended.get(&key) {
            for &consumer in consumers {
                if let Some(deps) = waiting.get_mut(&consumer) {
                    deps.remove(&key);
                    if deps.is_empty() {
                        ready.insert(consumer);
                    }
                }
            }
        }
    }
    if order.len() != groups.members.len() {
        return None;
    }
    let mut errors = BTreeMap::new();
    for key in &order {
        let members = &groups.members[key];
        let made = groups.produced.get(key)?;
        let mut triangles = Vec::new();
        for &cluster in made {
            triangles.extend(posed_triangles(dag, cluster, posed));
        }
        if triangles.is_empty() {
            return None;
        }
        let mut error = 0.0f32;
        for &member in members {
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
        let mut own = 0.0f32;
        for &member in members {
            if !groups.level0.contains(&member) {
                own = own.max(*errors.get(&dag.producer[member as usize])?);
            }
        }
        errors.insert(*key, error + own);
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
        for index in 0..self.lods.len() {
            let cluster = u32::try_from(index).ok()?;
            let sphere = spheres[index];
            let own = LodSphere {
                center: sphere.center,
                radius: sphere.radius,
                error: if groups.level0.contains(&cluster) {
                    0.0
                } else {
                    *errors.get(&self.producer[index])?
                },
            };
            let mut parent = own;
            parent.error = f32::INFINITY;
            let parent_group = self.parent_group[index];
            if parent_group != u32::MAX {
                let bound = enclose(
                    groups
                        .members
                        .get(&parent_group)?
                        .iter()
                        .map(|&member| spheres[member as usize]),
                );
                parent.center = bound.center;
                parent.radius = bound.radius;
                parent.error = errors[&parent_group];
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
