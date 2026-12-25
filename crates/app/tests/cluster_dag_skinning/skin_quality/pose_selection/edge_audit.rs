//! Exact edge-incidence experiment on one primitive at one CPU pose.
//!
//! Passing this test is NOT a coverage or topology certificate: an entire
//! closed surface attached at one vertex can disappear, and unrelated
//! coincident geometry can pair. It is not suitable for Certified selection or for GPU output.
use super::super::super::position_key;
use super::super::seams::MeshView;
use std::collections::{BTreeMap, BTreeSet};

type PointKey = [u32; 3];
type EdgeKey = (PointKey, PointKey);

#[derive(Clone, Copy)]
struct Incident {
    forward: bool,
    posed: [PointKey; 2],
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Failure {
    Invalid,
    DegenerateRawEdge,
    NonManifold,
    Winding,
    PosedGap,
    BoundaryChanged,
    ComponentsChanged,
}

/// Boundary edge: raw endpoints (canonical order), direction and posed
/// endpoints. Only exact bit identity is used, with signed zeros normalized.
fn boundary(view: &MeshView<'_>) -> Result<BTreeMap<EdgeKey, Incident>, Failure> {
    if view.triangles.is_empty() {
        return Err(Failure::Invalid);
    }
    let mut edges: BTreeMap<EdgeKey, Vec<Incident>> = BTreeMap::new();
    for tri in view.triangles {
        let mut raw = [[0; 3]; 3];
        let mut posed = [[0; 3]; 3];
        for (i, &index) in tri.iter().enumerate() {
            let p = view.raw.get(index as usize).ok_or(Failure::Invalid)?;
            let q = view.posed.get(index as usize).ok_or(Failure::Invalid)?;
            if p.iter().any(|v| !v.is_finite()) || !q.is_finite() {
                return Err(Failure::Invalid);
            }
            raw[i] = position_key(*p);
            posed[i] = position_key(q.to_array());
        }
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            if raw[i] == raw[j] {
                return Err(Failure::DegenerateRawEdge);
            }
            let forward = raw[i] < raw[j];
            let (a, b) = if forward { (i, j) } else { (j, i) };
            edges.entry((raw[a], raw[b])).or_default().push(Incident {
                forward,
                posed: [posed[a], posed[b]],
            });
        }
    }
    let mut boundary = BTreeMap::new();
    for (key, group) in edges {
        match group.as_slice() {
            [single] => {
                boundary.insert(key, *single);
            }
            [first, second] if first.forward == second.forward => return Err(Failure::Winding),
            [first, second] if first.posed != second.posed => return Err(Failure::PosedGap),
            [_, _] => (),
            _ => return Err(Failure::NonManifold),
        }
    }
    Ok(boundary)
}

fn root(parent: &mut [usize], mut node: usize) -> usize {
    while parent[node] != node {
        parent[node] = parent[parent[node]];
        node = parent[node];
    }
    node
}

// Necessary only: every index-connected source component must be touched,
// and a candidate triangle cannot join different source components. It does
// not prove a component is completely covered or exclude self-intersections.
fn components(source: &MeshView<'_>, candidate: &MeshView<'_>) -> Result<(), Failure> {
    if source.raw != candidate.raw {
        return Err(Failure::Invalid);
    }
    let mut parent: Vec<_> = (0..source.raw.len()).collect();
    let mut used = vec![false; parent.len()];
    for tri in source.triangles {
        let [a, b, c] = tri.map(|v| v as usize);
        if a >= parent.len() || b >= parent.len() || c >= parent.len() {
            return Err(Failure::Invalid);
        }
        used[a] = true;
        used[b] = true;
        used[c] = true;
        let first = root(&mut parent, a);
        for v in [b, c] {
            let other = root(&mut parent, v);
            parent[other] = first;
        }
    }
    let expected: BTreeSet<_> = (0..used.len())
        .filter(|&i| used[i])
        .map(|i| root(&mut parent, i))
        .collect();
    let mut actual = BTreeSet::new();
    for tri in candidate.triangles {
        let [a, b, c] = tri.map(|v| v as usize);
        if [a, b, c].iter().any(|&i| i >= used.len() || !used[i]) {
            return Err(Failure::ComponentsChanged);
        }
        let first = root(&mut parent, a);
        if root(&mut parent, b) != first || root(&mut parent, c) != first {
            return Err(Failure::ComponentsChanged);
        }
        actual.insert(first);
    }
    if actual != expected {
        return Err(Failure::ComponentsChanged);
    }
    Ok(())
}

pub(super) fn check(source: &MeshView<'_>, candidate: &MeshView<'_>) -> Result<(), Failure> {
    let before = boundary(source)?;
    let after = boundary(candidate)?;
    if before.len() != after.len()
        || before.iter().any(|(key, value)| {
            after
                .get(key)
                .is_none_or(|other| value.forward != other.forward || value.posed != other.posed)
        })
    {
        return Err(Failure::BoundaryChanged);
    }
    components(source, candidate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn exact_edges_allow_a_simplified_patch_but_reject_split_edge() {
        let raw = [
            [0., 0., 0.],
            [2., 0., 0.],
            [2., 2., 0.],
            [0., 2., 0.],
            [1., 1., 0.],
            [1., 0., 0.],
        ];
        let posed: Vec<_> = raw.iter().copied().map(Vec3::from_array).collect();
        let source = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
        let reduced = [[0, 1, 2], [0, 2, 3]];
        let split = [[0, 5, 2], [5, 1, 2], [0, 2, 3]];
        let view = MeshView {
            raw: &raw,
            posed: &posed,
            triangles: &source,
            owners: None,
        };
        assert_eq!(
            check(
                &view,
                &MeshView {
                    triangles: &reduced,
                    ..view
                }
            ),
            Ok(())
        );
        assert_eq!(
            check(
                &view,
                &MeshView {
                    triangles: &split,
                    ..view
                }
            ),
            Err(Failure::BoundaryChanged)
        );
    }

    #[test]
    fn split_vertices_with_different_poses_fail() {
        let raw = [
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [1., 0., 0.],
            [0., 0., 0.],
            [1., -1., 0.],
        ];
        let mut posed: Vec<_> = raw.iter().copied().map(Vec3::from_array).collect();
        posed[3].z = 0.25;
        let triangles = [[0, 1, 2], [3, 4, 5]];
        let view = MeshView {
            raw: &raw,
            posed: &posed,
            triangles: &triangles,
            owners: None,
        };
        assert_eq!(check(&view, &view), Err(Failure::PosedGap));
    }

    #[test]
    fn missing_closed_component_is_rejected() {
        let raw = [
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [3., 0., 0.],
            [4., 0., 0.],
            [3., 1., 0.],
            [3., 0., 1.],
        ];
        let posed: Vec<_> = raw.iter().copied().map(Vec3::from_array).collect();
        let one = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
        let mut both = one.to_vec();
        both.extend(one.iter().map(|t| t.map(|v| v + 4)));
        let source = MeshView {
            raw: &raw,
            posed: &posed,
            triangles: &both,
            owners: None,
        };
        assert_eq!(
            check(
                &source,
                &MeshView {
                    triangles: &one,
                    ..source
                }
            ),
            Err(Failure::ComponentsChanged)
        );
    }

    #[test]
    fn shared_vertex_component_loss_is_still_a_known_false_negative() {
        let raw = [
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [3., 0., 0.],
            [3., 1., 0.],
            [3., 0., 1.],
        ];
        let posed: Vec<_> = raw.iter().copied().map(Vec3::from_array).collect();
        let first = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];
        let mut both = first.to_vec();
        both.extend([[0, 5, 4], [0, 4, 6], [4, 5, 6], [5, 0, 6]]);
        let source = MeshView {
            raw: &raw,
            posed: &posed,
            triangles: &both,
            owners: None,
        };
        // Sharing vertex 0 makes both closed shells one index component;
        // this necessary check misses the loss of the second shell.
        assert_eq!(
            check(
                &source,
                &MeshView {
                    triangles: &first,
                    ..source
                }
            ),
            Ok(())
        );
    }
}
