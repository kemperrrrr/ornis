//! A representative changed group, not a proof of the simplifier's cause.
use std::collections::{BTreeMap, BTreeSet};

use ornis_assets::cluster_dag::ClusterDag;
use ornis_gltf::LoadedMesh;

type Boundary = BTreeMap<(u32, u32), bool>;

pub(super) fn describe(
    dag: &ClusterDag,
    outputs: &[u32],
    mesh: &LoadedMesh,
    before: &Boundary,
    after: &Boundary,
) -> String {
    let missing_edges = before
        .iter()
        .filter(|(edge, direction)| after.get(edge) != Some(direction))
        .count();
    let added_edges = after
        .iter()
        .filter(|(edge, direction)| before.get(edge) != Some(direction))
        .count();
    let vertices = |edges: &Boundary| {
        edges
            .keys()
            .flat_map(|&(a, b)| [a, b])
            .collect::<BTreeSet<_>>()
    };
    let (old, new) = (vertices(before), vertices(after));
    let removed: Vec<_> = old.difference(&new).copied().collect();
    let set = dag.clusters();
    let used: BTreeSet<_> = outputs
        .iter()
        .flat_map(|&i| set.corners(&set.meshlets[i as usize]))
        .flatten()
        .collect();
    let pos = |i: u32| mesh.positions.get(i as usize).map(|p| p.map(f32::to_bits));
    let skin = |i: u32| {
        Some((
            *mesh.joints.as_ref()?.get(i as usize)?,
            mesh.weights.as_ref()?.get(i as usize)?.map(f32::to_bits),
        ))
    };
    let (mut still_used, mut same_position_twin, mut same_skin_twin) = (0, 0, 0);
    for &v in &removed {
        still_used += usize::from(used.contains(&v));
        let p = pos(v);
        let t = skin(v);
        let twins = used
            .iter()
            .copied()
            .filter(|&other| other != v && p.is_some() && pos(other) == p);
        let mut found_position = false;
        let mut found_skin = false;
        for twin in twins {
            found_position = true;
            found_skin |= t.is_some() && skin(twin) == t;
        }
        same_position_twin += usize::from(found_position);
        same_skin_twin += usize::from(found_skin);
    }
    format!(
        "missing_edges={missing_edges} added_edges={added_edges} missing_vertices={} still_used={still_used} same_position_twin={same_position_twin} same_skin_twin={same_skin_twin}",
        removed.len()
    )
}
