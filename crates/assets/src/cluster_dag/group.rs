//! The partition of one round's clusters into groups, and the vertices on
//! the groups' borders.
//!
//! Two clusters are neighbours when they share an edge (by welded vertex
//! position, so a UV seam does not cut the adjacency), weighted by the
//! edges they share. A group grows from a seed by repeatedly taking the
//! free neighbour sharing the most edges with it (on a tie the lowest
//! cluster) up to the group size; the next seed is the free neighbour of
//! the last group with the fewest free neighbours (filling notches before
//! they close into small leftover groups), else the first free cluster.

use std::collections::BTreeMap;

use super::{DagSkin, input::SKIN_LANES};
use crate::meshlets::MeshletSet;

/// Group of a cluster no group holds yet.
const FREE: u32 = u32::MAX;

/// Corners in one triangle.
const TRIANGLE_CORNERS: usize = 3;

/// An undirected edge between two welded vertices, the lower first.
type Edge = (u32, u32);

/// The welded edges on the boundary of cluster `cluster`: the edges only
/// one of its triangles uses.
fn boundary(set: &MeshletSet, weld: &[u32], cluster: u32) -> Vec<Edge> {
    let mut uses: BTreeMap<Edge, u32> = BTreeMap::new();
    for corners in set.corners(&set.meshlets[cluster as usize]) {
        count_edges(&mut uses, corners.map(|vertex| weld[vertex as usize]));
    }
    uses.into_iter()
        .filter(|&(_, count)| count == 1)
        .map(|(edge, _)| edge)
        .collect()
}

/// Per entry of `pending`, its neighbours (entries of `pending`) and the
/// edges each shares with it, in entry order.
fn neighbours(set: &MeshletSet, weld: &[u32], pending: &[u32]) -> Vec<Vec<(u32, u32)>> {
    let mut sharing: BTreeMap<Edge, Vec<u32>> = BTreeMap::new();
    for (entry, &cluster) in (0..).zip(pending) {
        for edge in boundary(set, weld, cluster) {
            sharing.entry(edge).or_default().push(entry);
        }
    }
    let mut shared: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for entries in sharing.values() {
        for (at, &a) in entries.iter().enumerate() {
            for &b in &entries[at + 1..] {
                *shared.entry((a, b)).or_default() += 1;
                *shared.entry((b, a)).or_default() += 1;
            }
        }
    }
    let mut lists = vec![Vec::new(); pending.len()];
    for ((a, b), count) in shared {
        lists[a as usize].push((b, count));
    }
    lists
}

/// The greedy partition's state.
struct Grouper {
    /// Neighbours of each entry and the edges shared with each.
    neighbours: Vec<Vec<(u32, u32)>>,
    /// Group of each entry, or [`FREE`].
    group_of: Vec<u32>,
    /// No entry before this one is free.
    cursor: u32,
}

impl Grouper {
    /// Whether entry `entry` is in no group yet.
    fn free(&self, entry: u32) -> bool {
        self.group_of[entry as usize] == FREE
    }

    /// Free neighbours of entry `entry`.
    fn free_neighbours(&self, entry: u32) -> usize {
        let list = &self.neighbours[entry as usize];
        list.iter().filter(|&&(other, _)| self.free(other)).count()
    }

    /// The next seed after the group `last` (see the module docs);
    /// [`None`] once every entry is in a group.
    fn next_seed(&mut self, last: &[u32]) -> Option<u32> {
        let frontier = last
            .iter()
            .flat_map(|&entry| self.neighbours[entry as usize].iter())
            .map(|&(other, _)| other)
            .filter(|&other| self.free(other))
            .min_by_key(|&other| (self.free_neighbours(other), other));
        frontier.or_else(|| {
            let count = self.group_of.len() as u32;
            let free = (self.cursor..count).find(|&entry| self.free(entry));
            self.cursor = free.unwrap_or(count);
            free
        })
    }

    /// The free neighbour sharing the most edges with `members`, the lowest
    /// entry on a tie; [`None`] without a free neighbour.
    fn best(&self, members: &[u32]) -> Option<u32> {
        let mut shared: BTreeMap<u32, u32> = BTreeMap::new();
        for &entry in members {
            for &(other, count) in &self.neighbours[entry as usize] {
                if self.free(other) {
                    *shared.entry(other).or_default() += count;
                }
            }
        }
        let best = shared
            .into_iter()
            .max_by_key(|&(other, count)| (count, u32::MAX - other));
        best.map(|(other, _)| other)
    }

    /// Grows group `group` from `seed` to at most `size` entries.
    fn grow(&mut self, seed: u32, group: u32, size: usize) -> Vec<u32> {
        self.group_of[seed as usize] = group;
        let mut members = vec![seed];
        while members.len() < size {
            let Some(next) = self.best(&members) else {
                break;
            };
            self.group_of[next as usize] = group;
            members.push(next);
        }
        members
    }
}

/// The groups of at most `size` of the `pending` clusters of `set` (each a
/// list of clusters), welded by `weld`.
pub(super) fn partition(
    set: &MeshletSet,
    weld: &[u32],
    pending: &[u32],
    size: usize,
) -> Vec<Vec<u32>> {
    let mut grouper = Grouper {
        neighbours: neighbours(set, weld, pending),
        group_of: vec![FREE; pending.len()],
        cursor: 0,
    };
    let mut groups: Vec<Vec<u32>> = Vec::new();
    while let Some(seed) = grouper.next_seed(groups.last().map_or(&[][..], Vec::as_slice)) {
        let members = grouper.grow(seed, groups.len() as u32, size);
        groups.push(members);
    }
    groups
        .into_iter()
        .map(|members| {
            members
                .iter()
                .map(|&entry| pending[entry as usize])
                .collect()
        })
        .collect()
}

/// Per welded vertex whether it lies on the open boundary of the triangle
/// list `indices` (an edge only one triangle uses, by welded position);
/// all `false` unless `lock`.
pub(super) fn open_boundary(indices: &[u32], weld: &[u32], lock: bool) -> Vec<bool> {
    let mut rim = vec![false; weld.len()];
    if !lock {
        return rim;
    }
    let mut uses: BTreeMap<Edge, u32> = BTreeMap::new();
    for corners in indices.chunks_exact(TRIANGLE_CORNERS) {
        let welded: [u32; TRIANGLE_CORNERS] =
            std::array::from_fn(|corner| weld[corners[corner] as usize]);
        let degenerate = welded[0] == welded[1] || welded[1] == welded[2] || welded[0] == welded[2];
        if !degenerate {
            count_edges(&mut uses, welded);
        }
    }
    let open = uses.into_iter().filter(|&(_, count)| count == 1);
    for ((a, b), _) in open {
        rim[a as usize] = true;
        rim[b as usize] = true;
    }
    rim
}

/// Per welded vertex whether the skinning of `skin` locks it on every
/// level: welded vertices joined by an edge whose ends carry different
/// dominant joints, and welded vertices whose split copies carry
/// different skinning lanes. A locked vertex cannot be collapsed away,
/// so no collapse crosses a dominant-joint boundary, and split copies
/// that a pose would separate are never moved together along their seam.
/// `skin` must hold one entry per position `weld` was taken from.
pub(super) fn skin_locks(indices: &[u32], weld: &[u32], skin: &DagSkin<'_>) -> Vec<bool> {
    debug_assert_eq!(skin.joints.len(), weld.len());
    let mut locks = vec![false; weld.len()];
    let dominant: Vec<u16> = (0..skin.joints.len())
        .map(|vertex| skin.dominant(vertex))
        .collect();
    for corners in indices.chunks_exact(TRIANGLE_CORNERS) {
        for &(a, b) in &[
            (corners[0], corners[1]),
            (corners[1], corners[2]),
            (corners[2], corners[0]),
        ] {
            if dominant[a as usize] != dominant[b as usize] {
                locks[weld[a as usize] as usize] = true;
                locks[weld[b as usize] as usize] = true;
            }
        }
    }
    let mut seen: Vec<Option<([u16; SKIN_LANES], [f32; SKIN_LANES])>> = vec![None; weld.len()];
    for (vertex, &welded) in weld.iter().enumerate() {
        let lanes = (skin.joints[vertex], skin.weights[vertex]);
        let at = &mut seen[welded as usize];
        match at {
            None => *at = Some(lanes),
            Some(first) if *first != lanes => locks[welded as usize] = true,
            Some(_) => {}
        }
    }
    locks
}

/// Counts the three edges of the welded triangle `welded` into `uses`.
fn count_edges(uses: &mut BTreeMap<Edge, u32>, welded: [u32; TRIANGLE_CORNERS]) {
    for (from, to) in [(0, 1), (1, 2), (2, 0)] {
        let (a, b) = (welded[from], welded[to]);
        *uses.entry((a.min(b), a.max(b))).or_default() += 1;
    }
}

/// Per source vertex whether it is locked for one round: on the border of
/// two of `groups`, or on the `rim` (per welded vertex, see
/// [`open_boundary`]). By welded position, so every vertex at a locked
/// position is locked.
pub(super) fn borders(
    set: &MeshletSet,
    weld: &[u32],
    groups: &[Vec<u32>],
    rim: &[bool],
) -> Vec<bool> {
    let touches = (0..).zip(groups).flat_map(|(group, members)| {
        members.iter().flat_map(move |&cluster| {
            let vertices = set.meshlet_vertices(&set.meshlets[cluster as usize]);
            vertices
                .iter()
                .map(move |&vertex| (weld[vertex as usize] as usize, group))
        })
    });
    let mut owner = vec![FREE; weld.len()];
    let mut border = vec![false; weld.len()];
    for (welded, group) in touches {
        match owner[welded] {
            FREE => owner[welded] = group,
            first if first != group => border[welded] = true,
            _ => {}
        }
    }
    weld.iter()
        .map(|&welded| border[welded as usize] || rim[welded as usize])
        .collect()
}
