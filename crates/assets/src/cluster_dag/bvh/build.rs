//! The build of a [`DagBvh`] from the groups a DAG build simplified (see
//! the module docs of `cluster_dag::bvh`).

use super::super::reduce::merge;
use super::super::{ClusterDag, LodSphere};
use super::{BVH_WIDTH, BvhChildren, BvhNode, DagBvh};

/// `log2` of [`BVH_WIDTH`]: a full tree of depth `d` has `8^d` leaves.
const WIDTH_BITS: u32 = 3;

const _: () = assert!(1 << WIDTH_BITS == BVH_WIDTH);

/// Growth of a merged sphere's radius per unit of its radius and the
/// magnitudes of its centre (`2⁻¹⁸`, 32 `f32` ulps of them): several times
/// the rounding of a merge, so a node's sphere holds its children's as
/// computed, not only in exact arithmetic.
const PAD: f32 = 1.0 / 262_144.0;

/// A group the DAG build simplified: the level of the clusters it made,
/// and its members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::cluster_dag) struct SimplifiedGroup {
    /// The level its clusters went to.
    pub(in crate::cluster_dag) level: usize,
    /// The clusters it simplified.
    pub(in crate::cluster_dag) members: Vec<u32>,
}

/// A node under construction.
struct Draft {
    /// See [`BvhNode::lod`].
    lod: LodSphere,
    /// The bounds of the clusters below (the error unused).
    bounds: LodSphere,
    /// What lies below.
    below: Below,
}

/// What lies below a [`Draft`].
enum Below {
    /// A leaf's clusters.
    Clusters(Vec<u32>),
    /// Other drafts.
    Nodes(Vec<usize>),
}

/// The drafts of one build over the clusters of `dag`.
struct Builder<'a> {
    /// The DAG the hierarchy is built over.
    dag: &'a ClusterDag,
    /// Every draft made so far, by index.
    drafts: Vec<Draft>,
}

impl DagBvh {
    /// The hierarchy over the `groups` that simplified while `dag` was
    /// built, and its roots; empty for an empty DAG.
    pub(in crate::cluster_dag) fn build(dag: &ClusterDag, groups: Vec<SimplifiedGroup>) -> Self {
        let mut builder = Builder {
            dag,
            drafts: Vec::new(),
        };
        let mut tops = builder.level_tops(groups);
        let root = (!tops.is_empty()).then(|| builder.tree(&mut tops, false));
        root.map(|root| builder.flatten(root)).unwrap_or_default()
    }
}

impl Builder<'_> {
    /// One tree per level over its leaves, the roots of the DAG last: the
    /// tops each level hangs under the root by (its tree's root, or that
    /// root's children when it is not full, which saves a level).
    fn level_tops(&mut self, groups: Vec<SimplifiedGroup>) -> Vec<usize> {
        let levels = self.dag.clusters.levels.len();
        let mut leaves = vec![Vec::new(); levels + 1];
        for group in groups {
            let leaf = self.leaf(group.members);
            leaves[group.level].push(leaf);
        }
        let lods = &self.dag.lods;
        let roots = (0..lods.len() as u32).filter(|&c| lods[c as usize].parent.error.is_infinite());
        for root in roots.collect::<Vec<_>>() {
            let leaf = self.leaf(vec![root]);
            leaves[levels].push(leaf);
        }
        let mut tops = Vec::new();
        for mut level in leaves.into_iter().filter(|level| !level.is_empty()) {
            let top = self.tree(&mut level, true);
            match &self.drafts[top].below {
                Below::Nodes(children) if children.len() < BVH_WIDTH => tops.extend(children),
                _ => tops.push(top),
            }
        }
        tops
    }

    /// A tree over the drafts `items` (at least one): the item itself, or
    /// a node over children as full as the depth allows, split along the
    /// widest spread of the centres when `spatial`, in order otherwise.
    fn tree(&mut self, items: &mut [usize], spatial: bool) -> usize {
        if let [item] = items {
            return *item;
        }
        if items.len() <= BVH_WIDTH {
            return self.node(items.to_vec());
        }
        let sizes = split_sizes(items.len());
        if spatial {
            self.order(items, &sizes);
        }
        let mut children = Vec::with_capacity(BVH_WIDTH);
        let mut rest = items;
        for size in sizes {
            let (part, tail) = rest.split_at_mut(size);
            children.push(self.tree(part, spatial));
            rest = tail;
        }
        self.node(children)
    }

    /// Orders `items` so that consecutive runs of `sizes` lie together in
    /// space: halves the runs, sorts along the widest spread of the
    /// centres and splits there, then recurses into each half.
    fn order(&self, items: &mut [usize], sizes: &[usize]) {
        if sizes.len() < 2 {
            return;
        }
        let (low_sizes, high_sizes) = sizes.split_at(sizes.len() / 2);
        let axis = self.widest_axis(items);
        let key = |item: &usize| self.drafts[*item].bounds.center[axis];
        items.sort_by(|a, b| key(a).total_cmp(&key(b)).then(a.cmp(b)));
        let (low, high) = items.split_at_mut(low_sizes.iter().sum());
        self.order(low, low_sizes);
        self.order(high, high_sizes);
    }

    /// The axis along which the centres of `items` spread the most (the
    /// first of equal ones).
    fn widest_axis(&self, items: &[usize]) -> usize {
        let spread = |axis: usize| {
            let lanes = items
                .iter()
                .map(|&item| self.drafts[item].bounds.center[axis]);
            let (low, high) = lanes.fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), x| {
                (low.min(x), high.max(x))
            });
            high - low
        };
        let spreads = [0, 1, 2].map(spread);
        (0..spreads.len()).fold(0, |best, axis| {
            if spreads[axis] > spreads[best] {
                axis
            } else {
                best
            }
        })
    }

    /// A leaf over the clusters `members`: their parent spheres (one, for
    /// a group) and their bounds.
    fn leaf(&mut self, members: Vec<u32>) -> usize {
        let lods = &self.dag.lods;
        let meshlets = &self.dag.clusters.meshlets;
        let lod = merge(members.iter().map(|&c| lods[c as usize].parent));
        let bounds = merge(members.iter().map(|&c| {
            let meshlet = &meshlets[c as usize];
            LodSphere {
                center: meshlet.center,
                radius: meshlet.radius,
                error: 0.0,
            }
        }));
        self.push(lod, bounds, Below::Clusters(members))
    }

    /// A node over the drafts `children`.
    fn node(&mut self, children: Vec<usize>) -> usize {
        let drafts = &self.drafts;
        let lod = merge(children.iter().map(|&child| drafts[child].lod));
        let bounds = merge(children.iter().map(|&child| drafts[child].bounds));
        self.push(lod, bounds, Below::Nodes(children))
    }

    /// Adds a draft with its spheres padded ([`PAD`]); its index.
    fn push(&mut self, lod: LodSphere, bounds: LodSphere, below: Below) -> usize {
        let index = self.drafts.len();
        self.drafts.push(Draft {
            lod: padded(lod),
            bounds: padded(bounds),
            below,
        });
        index
    }

    /// The tree under the draft `root`, breadth first.
    fn flatten(&self, root: usize) -> DagBvh {
        let mut bvh = DagBvh::default();
        let mut order = vec![(root, 1)];
        let mut next = 0;
        while let Some(&(draft, depth)) = order.get(next) {
            next += 1;
            let Draft { lod, bounds, below } = &self.drafts[draft];
            let children = match below {
                Below::Clusters(members) => {
                    let first = bvh.clusters.len() as u32;
                    bvh.clusters.extend(members);
                    BvhChildren::Clusters(first..bvh.clusters.len() as u32)
                }
                Below::Nodes(children) => {
                    let first = order.len() as u32;
                    order.extend(children.iter().map(|&child| (child, depth + 1)));
                    BvhChildren::Nodes(first..order.len() as u32)
                }
            };
            bvh.depth = bvh.depth.max(depth);
            bvh.nodes.push(BvhNode {
                lod: *lod,
                center: bounds.center,
                radius: bounds.radius,
                children,
            });
        }
        bvh
    }
}

/// `sphere` with its radius grown by [`PAD`] of its radius and the
/// magnitudes of its centre.
fn padded(sphere: LodSphere) -> LodSphere {
    let magnitude = sphere.radius + sphere.center.iter().map(|x| x.abs()).sum::<f32>();
    LodSphere {
        radius: sphere.radius + PAD * magnitude,
        ..sphere
    }
}

/// The sizes of the [`BVH_WIDTH`] children of a node over `count` items
/// (more than [`BVH_WIDTH`]): each at least the largest power of the width
/// below `count` over the width, the rest handed out front to back up to
/// that power, so no child is more than one level deeper than another.
fn split_sizes(count: usize) -> [usize; BVH_WIDTH] {
    let largest = 1 << (count.ilog2() / WIDTH_BITS * WIDTH_BITS);
    let smallest = largest >> WIDTH_BITS;
    let mut extra = count - largest;
    std::array::from_fn(|_| {
        let size = extra.min(largest - smallest);
        extra -= size;
        smallest + size
    })
}

#[cfg(test)]
mod tests {
    use super::{BVH_WIDTH, split_sizes};

    #[test]
    fn children_split_as_evenly_as_the_depth_allows() {
        for count in BVH_WIDTH + 1..2_000 {
            let sizes = split_sizes(count);
            assert_eq!(sizes.iter().sum::<usize>(), count, "{count}");
            assert!(sizes.iter().all(|&size| size > 0), "{count}: {sizes:?}");
            // Levels of a tree over `size` items: the least `k` with `8^k ≥ size`.
            let depth = |size: usize| (0..).find(|&k| BVH_WIDTH.pow(k) >= size).unwrap_or(0);
            let depths = sizes.map(depth);
            let (low, high) = (depths.iter().min(), depths.iter().max());
            assert!(
                high.zip(low).is_some_and(|(h, l)| h - l <= 1),
                "{count}: {sizes:?}"
            );
        }
        assert_eq!(split_sizes(9), [2, 1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(split_sizes(64), [8; BVH_WIDTH]);
        assert_eq!(split_sizes(100), [44, 8, 8, 8, 8, 8, 8, 8]);
    }
}
