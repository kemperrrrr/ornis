//! Where the meshlet culling's hierarchy walk starts (#385): not at the
//! root but at its seeds — the nodes of the deepest depth with at most
//! [`MAX_SEEDS`] of them, with every leaf above that depth (a leaf has no
//! node below to stand for it). Each depth above them would cost the walk
//! one dependent dispatch while testing a handful of nodes per instance;
//! the seeds test those depths' work at once.
//!
//! A node's LOD sphere bounds those of every group below with their
//! largest error, and its bounds every cluster below: a node the walk
//! would have dropped above a seed leaves nothing the seed's subtree
//! draws or keeps, so the seeded walk finds the same pairs — only tests
//! a few more nodes.

use ornis_assets::cluster_dag::{GPU_LEAF_BIT, GPU_LINK_WORDS};

/// Seeds of a walk at most: one workgroup of entries per listed instance.
pub(crate) const MAX_SEEDS: u32 = 64;

/// The seeds of a breadth-first hierarchy of `widths` nodes per depth
/// whose `tree` starts with one link per node (its first child, then its
/// child count with [`GPU_LEAF_BIT`] for a leaf), and the widths of the
/// walk from them: the seeds, then each depth below theirs. [`None`] for
/// an empty hierarchy or a tree without the links its widths number.
pub(crate) fn walk_seeds(widths: &[u32], tree: &[u32]) -> Option<(Vec<u32>, Vec<u32>)> {
    let leaf = |node: u32| {
        let at = node as usize * GPU_LINK_WORDS + 1;
        tree.get(at).map(|&span| span >= GPU_LEAF_BIT)
    };
    let mut leaves = Vec::new();
    let mut chosen = None;
    let mut first = 0u32;
    for (depth, &width) in widths.iter().enumerate() {
        let level = first..first.checked_add(width)?;
        if leaves.len() as u64 + u64::from(width) > u64::from(MAX_SEEDS) {
            break;
        }
        let seeds: Vec<u32> = leaves.iter().copied().chain(level.clone()).collect();
        chosen = Some((depth, seeds));
        for node in level.clone() {
            if leaf(node)? {
                leaves.push(node);
            }
        }
        first = level.end;
    }
    // The root alone is always a seed: one node fits.
    let (depth, seeds) = chosen?;
    let below = widths.get(depth + 1..).unwrap_or_default();
    let walk = std::iter::once(seeds.len() as u32)
        .chain(below.iter().copied())
        .collect();
    Some((seeds, walk))
}
