//! Experimental persistent dynamic AABB tree broadphase.
//!
//! Implements the ideas from `docs/quality/broadphase-reference-2026-08-29.md`
//! (Box3D/Jolt review) without copying their C/C++ source: a persistent proxy
//! per body, a fat AABB margin, separate static/dynamic trees and an
//! active/moved-body list so a step only re-queries bodies that actually
//! moved. The candidate-pair contract is identical to the other backends
//! (`(lower_handle, higher_handle)`, deterministic after sorting).
//!
//! This is an experimental backend. Compare it against `SweepAndPrune` and
//! `UniformGrid` through the physics benchmarks before choosing a default.
//!
//! Matrix 2026-09-09 (`probe_100k`, cold): candidate pairs are identical to
//! `UniformGrid` on all five 10k scenes (tiled/giant_floor/sparse/
//! islands/heterogeneous). AVL-style single rotations on the insert climb
//! (plus `height` maintenance in `refit_node`) brought depth from 87 to
//! ≤24 on 2000 grid-ordered bodies; the 10k matrix now beats the grid on
//! tiled (68 vs 121 ms), giant_floor (97 vs 141 ms) and islands (13.5 vs
//! 21.7 ms) and ties on sparse/hetero. 100k tiled: tree 759 ms vs grid-8
//! 604 ms — same band, ~10x under the historical 8 s grid number.
//!
//! Stays explicit opt-in for dense worlds; `Auto` routes sparse worlds here
//! since pair buffering. The remaining gap vs the incremental grid is
//! settled dense scenes (the tree rebuilds its sorted vec each update).

use rustc_hash::FxHashSet;

use glam::Vec3;

use crate::body::{BodyType, RigidBody};
use crate::broadphase::{BroadPhase, BroadPhaseStats, HALF_SPEC_MARGIN};
use crate::math::AABB;

#[derive(Clone, Copy)]
enum ProxyRefreshAction {
    Insert,
    Flip,
    Refit,
    Keep,
}

/// Which tree a proxy belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TreeKind {
    Static,
    Dynamic,
}

/// Per-body proxy. The node index in its tree is stable across moves; removal
/// uses a free list so body handles (== body indices) stay valid after a
/// `swap_remove` shrinks the body slice.
#[derive(Debug, Clone)]
struct Proxy {
    kind: TreeKind,
    node: usize,
    /// Fat AABB: the inserted box, expanded so small moves need no re-insert.
    fat: AABB,
    /// Set when the body moved this update; cleared after the pair query.
    moved: bool,
}

/// Binary AABB tree node (Box3D `b3DynamicTree` shape): leaf carries a body
/// index, internal nodes carry the union box of their children.
#[derive(Debug, Clone)]
struct Node {
    aabb: AABB,
    parent: Option<usize>,
    child1: Option<usize>,
    child2: Option<usize>,
    /// Leaf nodes reference a body index; internal nodes are `None`.
    body: Option<usize>,
    /// Leaf height is 0; internal height is one plus the taller child.
    /// Maintained by `refit_node`; stale values only cost query depth,
    /// never correctness (queries prune on AABBs, not heights).
    height: i32,
}

/// One AABB tree over a set of body proxies, stored in a node pool with a free list.
#[derive(Debug, Clone, Default)]
struct Tree {
    nodes: Vec<Node>,
    free: Vec<usize>,
    root: Option<usize>,
}

impl Tree {
    fn alloc_node(&mut self, aabb: AABB, body: Option<usize>, height: i32) -> usize {
        if let Some(i) = self.free.pop() {
            self.nodes[i] = Node {
                aabb,
                parent: None,
                child1: None,
                child2: None,
                body,
                height,
            };
            i
        } else {
            self.nodes.push(Node {
                aabb,
                parent: None,
                child1: None,
                child2: None,
                body,
                height,
            });
            self.nodes.len() - 1
        }
    }

    fn free_node(&mut self, i: usize) {
        self.nodes[i].parent = None;
        self.nodes[i].child1 = None;
        self.nodes[i].child2 = None;
        self.nodes[i].body = None;
        self.free.push(i);
    }

    fn insert_as_root(&mut self, leaf: usize) {
        self.root = Some(leaf);
        self.nodes[leaf].parent = None;
    }

    fn find_best_sibling(&self, root: usize, leaf_aabb: AABB) -> usize {
        let mut node = root;
        while let (Some(c1), Some(c2)) = (self.nodes[node].child1, self.nodes[node].child2) {
            let area = self.nodes[node].aabb.union_area();
            let combined_area = self.nodes[node].aabb.union(&leaf_aabb).union_area();
            let cost = 2.0 * combined_area;
            let descent = 2.0 * (combined_area - area);
            let cost1 = self.nodes[c1].aabb.union(&leaf_aabb).union_area() + descent;
            let cost2 = self.nodes[c2].aabb.union(&leaf_aabb).union_area() + descent;
            if cost < cost1 && cost < cost2 {
                break;
            }
            node = if cost1 < cost2 { c1 } else { c2 };
        }
        node
    }

    fn wire_new_parent(
        &mut self,
        old_parent: Option<usize>,
        new_parent: usize,
        node: usize,
        leaf: usize,
    ) {
        self.nodes[new_parent].parent = old_parent;
        self.nodes[new_parent].child1 = Some(node);
        self.nodes[new_parent].child2 = Some(leaf);
        self.nodes[node].parent = Some(new_parent);
        self.nodes[leaf].parent = Some(new_parent);
        if let Some(p) = old_parent {
            if self.nodes[p].child1 == Some(node) {
                self.nodes[p].child1 = Some(new_parent);
            } else {
                self.nodes[p].child2 = Some(new_parent);
            }
        } else {
            self.root = Some(new_parent);
        }
    }

    fn rebalance_step(&mut self, c: usize) -> Option<usize> {
        Self::refit_node(&mut self.nodes, c);
        let balanced = self.rotate(c);
        self.nodes[balanced].parent
    }

    fn rebalance_from(&mut self, start: Option<usize>) {
        let mut current = start;
        let _ = std::iter::repeat(()).try_for_each(|()| match current {
            Some(c) => {
                current = self.rebalance_step(c);
                std::ops::ControlFlow::Continue(())
            }
            None => std::ops::ControlFlow::Break(()),
        });
    }

    fn attach_leaf_under(&mut self, root: usize, leaf: usize) {
        let leaf_aabb = self.nodes[leaf].aabb;
        let sibling = self.find_best_sibling(root, leaf_aabb);
        let old_parent = self.nodes[sibling].parent;
        let combined = self.nodes[sibling].aabb.union(&leaf_aabb);
        let height = 1 + self.nodes[sibling].height;
        let new_parent = self.alloc_node(combined, None, height);
        self.wire_new_parent(old_parent, new_parent, sibling, leaf);
        self.rebalance_from(self.nodes[leaf].parent);
    }

    fn insert_leaf(&mut self, leaf: usize) {
        match self.root {
            None => self.insert_as_root(leaf),
            Some(root) => self.attach_leaf_under(root, leaf),
        }
    }

    fn detach_leaf(&mut self, leaf: usize) -> Option<(usize, Option<usize>)> {
        let parent = self.nodes[leaf].parent;
        self.nodes[leaf].parent = None;
        let Some(parent) = parent else {
            self.root = None;
            return None;
        };
        let grandparent = self.nodes[parent].parent;
        let sibling = if self.nodes[parent].child1 == Some(leaf) {
            self.nodes[parent].child2?
        } else {
            self.nodes[parent].child1?
        };
        if let Some(gp) = grandparent {
            if self.nodes[gp].child1 == Some(parent) {
                self.nodes[gp].child1 = Some(sibling);
            } else {
                self.nodes[gp].child2 = Some(sibling);
            }
            self.nodes[sibling].parent = Some(gp);
        } else {
            self.root = Some(sibling);
            self.nodes[sibling].parent = None;
        }
        Some((parent, grandparent))
    }

    fn refit_ancestors(&mut self, start: Option<usize>) {
        let mut current = start;
        let _ = std::iter::repeat(()).try_for_each(|()| match current {
            Some(c) => {
                Self::refit_node(&mut self.nodes, c);
                current = self.nodes[c].parent;
                std::ops::ControlFlow::Continue(())
            }
            None => std::ops::ControlFlow::Break(()),
        });
    }

    fn remove_leaf(&mut self, leaf: usize) {
        if let Some((parent, grandparent)) = self.detach_leaf(leaf) {
            self.free_node(parent);
            self.refit_ancestors(grandparent);
        }
    }

    /// Recomputes an internal node's union box and height from its children.
    /// Leaves are left alone (their box/height are set at alloc/insert).
    fn refit_node(nodes: &mut [Node], node: usize) {
        if let (Some(c1), Some(c2)) = (nodes[node].child1, nodes[node].child2) {
            let aabb = nodes[c1].aabb.union(&nodes[c2].aabb);
            let height = 1 + nodes[c1].height.max(nodes[c2].height);
            nodes[node].aabb = aabb;
            nodes[node].height = height;
        }
    }

    /// Sets both children of an internal node (and their parent links).
    fn link(&mut self, parent: usize, child1: usize, child2: usize) {
        self.nodes[parent].child1 = Some(child1);
        self.nodes[parent].child2 = Some(child2);
        self.nodes[child1].parent = Some(parent);
        self.nodes[child2].parent = Some(parent);
    }

    /// Moves `new_root` into the tree slot `old_root` occupied. The parent
    /// must be captured *before* any `link` calls (they overwrite parent
    /// pointers, so reading it after would self-loop the tree).
    fn relink_above(&mut self, parent: Option<usize>, old_root: usize, new_root: usize) {
        self.nodes[new_root].parent = parent;
        if let Some(p) = parent {
            if self.nodes[p].child1 == Some(old_root) {
                self.nodes[p].child1 = Some(new_root);
            } else {
                debug_assert_eq!(self.nodes[p].child2, Some(old_root));
                self.nodes[p].child2 = Some(new_root);
            }
        } else {
            self.root = Some(new_root);
        }
    }

    fn plan_rotation(&self, a: usize) -> Option<(Option<usize>, [usize; 4])> {
        let (b, c) = (self.nodes[a].child1?, self.nodes[a].child2?);
        let (bh, ch) = (self.nodes[b].height, self.nodes[c].height);
        let parent = self.nodes[a].parent;
        if ch > bh + 1 {
            let (f, g) = (self.nodes[c].child1?, self.nodes[c].child2?);
            if self.nodes[f].height >= self.nodes[g].height {
                Some((parent, [c, b, g, f]))
            } else {
                Some((parent, [c, b, f, g]))
            }
        } else if bh > ch + 1 {
            let (f, g) = (self.nodes[b].child1?, self.nodes[b].child2?);
            if self.nodes[g].height >= self.nodes[f].height {
                Some((parent, [b, f, c, g]))
            } else {
                Some((parent, [b, g, c, f]))
            }
        } else {
            None
        }
    }

    fn apply_rotation(&mut self, a: usize, parent: Option<usize>, plan: [usize; 4]) -> usize {
        let [promoted, a_c1, a_c2, promoted_other] = plan;
        self.link(a, a_c1, a_c2);
        self.link(promoted, a, promoted_other);
        self.relink_above(parent, a, promoted);
        Self::refit_node(&mut self.nodes, a);
        Self::refit_node(&mut self.nodes, promoted);
        promoted
    }

    fn rotate(&mut self, a: usize) -> usize {
        match self.plan_rotation(a) {
            Some((parent, plan)) => self.apply_rotation(a, parent, plan),
            None => a,
        }
    }

    /// Collect every leaf body whose AABB overlaps `target`.
    fn query(&self, target: &AABB, out: &mut Vec<usize>) {
        let Some(root) = self.root else {
            return;
        };
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if !self.nodes[node].aabb.overlaps(target) {
                continue;
            }
            let (Some(c1), Some(c2)) = (self.nodes[node].child1, self.nodes[node].child2) else {
                if let Some(body) = self.nodes[node].body {
                    out.push(body);
                }
                continue;
            };
            stack.push(c2);
            stack.push(c1);
        }
    }
}

/// Persistent dynamic AABB tree broadphase.
///
/// Query acceleration (R5): the same live trees also serve read-only scene
/// queries (ray / AABB / shape casts) through the `query_*` methods below,
/// in the spirit of Box3D `b3DynamicTree_RayCast` / `b3DynamicTree_BoxCast`
/// (segment-AABB prefilter plus slab pruning, closest-first traversal) but
/// implemented independently over this module's node layout. The query pass
/// never inserts, removes or rebalances: it holds only `&self`, so the
/// borrow checker pins the no-mutation invariant for the whole traversal.
/// Consistency for the pass is fixed by [`DynamicAabbTree::generation`]
/// (recorded at bind time) plus [`DynamicAabbTree::is_fresh_for`] (every
/// current base AABB still sits inside its proxy fat); anything stale takes
/// the explicit brute-force fallback in the query pipeline, never a silent
/// miss.
pub struct DynamicAabbTree {
    proxies: Vec<Option<Proxy>>,
    static_tree: Tree,
    dynamic_tree: Tree,
    active: Vec<(usize, usize)>,
    stats: BroadPhaseStats,
    /// Monotonic update counter: recorded by a query view at bind time so a
    /// pass can name the tree state it runs against. The counter alone does
    /// not prove freshness (bodies may move without an update); the
    /// fat-containment probe in [`DynamicAabbTree::is_fresh_for`] does.
    generation: u64,
    /// Reused query output buffer: one allocation total instead of one per
    /// dynamic body per update.
    scratch: Vec<usize>,
    /// Persistent pair buffer: pairs where neither endpoint was dirty are
    /// retained across updates without re-query (see `refresh_proxies` for
    /// the exact dirty rule). Cleared on any body-count change, where
    /// `swap_remove` remapping could otherwise alias identities.
    active_set: FxHashSet<(usize, usize)>,
    /// Swept box seen per body on the previous update. Dirty means the
    /// swept box (or the filter/type meta) changed; clean pairs are
    /// *exactly* reusable because the filter is a pure function of current
    /// swept boxes and meta.
    prev_swept: Vec<AABB>,
    /// `(is_trigger, collision_layer, collision_mask)` per body, mirroring
    /// the grid's `prev_meta` (body type lives in the proxy kind).
    prev_filter: Vec<(bool, u32, u32)>,
}

impl Default for DynamicAabbTree {
    fn default() -> Self {
        Self::new()
    }
}

impl DynamicAabbTree {
    /// Creates an empty tree backend.
    pub fn new() -> Self {
        Self {
            proxies: Vec::new(),
            static_tree: Tree::default(),
            dynamic_tree: Tree::default(),
            active: Vec::new(),
            stats: BroadPhaseStats::default(),
            scratch: Vec::new(),
            active_set: FxHashSet::default(),
            prev_swept: Vec::new(),
            prev_filter: Vec::new(),
            generation: 0,
        }
    }

    fn fat_aabb(swept: AABB) -> AABB {
        const FAT_MARGIN_MUL: f32 = 4.0;
        const FAT_MARGIN: f32 = HALF_SPEC_MARGIN * FAT_MARGIN_MUL;
        AABB {
            min: Vec3::new(
                swept.min.x - FAT_MARGIN,
                swept.min.y - FAT_MARGIN,
                swept.min.z - FAT_MARGIN,
            ),
            max: Vec3::new(
                swept.max.x + FAT_MARGIN,
                swept.max.y + FAT_MARGIN,
                swept.max.z + FAT_MARGIN,
            ),
        }
    }

    fn tree_of(&mut self, kind: TreeKind) -> &mut Tree {
        match kind {
            TreeKind::Static => &mut self.static_tree,
            TreeKind::Dynamic => &mut self.dynamic_tree,
        }
    }
}

impl DynamicAabbTree {
    fn begin_update(&mut self, body_count: usize) -> bool {
        self.stats = BroadPhaseStats {
            body_count,
            ..BroadPhaseStats::default()
        };
        self.generation = self.generation.wrapping_add(1);
        body_count != self.proxies.len()
    }

    fn apply_dirty_pairs(&mut self, bodies: &[RigidBody], swept: &[AABB], dirty: &[usize]) {
        let dirty_set: FxHashSet<usize> = dirty.iter().copied().collect();
        self.active_set
            .retain(|(a, b)| !dirty_set.contains(a) && !dirty_set.contains(b));
        self.query_dynamic(bodies, swept, dirty);
    }

    fn update_active_pairs(
        &mut self,
        bodies: &[RigidBody],
        swept: &[AABB],
        dynamic: &[usize],
        dirty: &[usize],
        full_rebuild: bool,
    ) {
        match (full_rebuild, dirty.is_empty()) {
            (true, _) => {
                self.active_set.clear();
                self.query_dynamic(bodies, swept, dynamic);
            }
            (false, false) => self.apply_dirty_pairs(bodies, swept, dirty),
            (false, true) => {}
        }
    }

    fn finalize_update(&mut self) {
        self.active.clear();
        self.active.extend(self.active_set.iter().copied());
        self.active.sort_unstable();
        self.stats.candidate_pairs = self.active.len();
        for proxy in self.proxies.iter_mut().flatten() {
            proxy.moved = false;
        }
    }
}

impl BroadPhase for DynamicAabbTree {
    fn update(
        &mut self,
        bodies: &[RigidBody],
        sub_dt: f32,
        prev: Option<&[crate::broadphase::PrevPose]>,
    ) {
        let full = self.begin_update(bodies.len());
        let swept = crate::broadphase::swept_aabbs(bodies, sub_dt, prev);
        self.sync_proxies(bodies.len());
        let (dynamic, dirty, static_changed) = self.refresh_proxies(bodies, &swept);
        self.update_active_pairs(bodies, &swept, &dynamic, &dirty, full || static_changed);
        self.finalize_update();
    }

    fn active(&self) -> &[(usize, usize)] {
        &self.active
    }

    fn stats(&self) -> BroadPhaseStats {
        self.stats
    }
}

/// Read-only query acceleration over the live trees (R5).
///
/// All traversals below hold only `&self`: no inserts, removals or
/// rebalances happen during a query pass. Pruning is conservative on two
/// levels, mirroring the Box3D `b3DynamicTree` query family without copying
/// it: node tests run against the *fat* AABBs (which contain the swept
/// boxes, which contain the base boxes), and any degenerate test (NaN
/// bounds) fails open — the node is visited instead of pruned, so a bad
/// bound can only cost time, never a hit. Exact per-shape kernels run after
/// the traversal in ascending handle order with the same strict-minimum /
/// stable-sort tie rules as the brute-force pipeline, so tree results are
/// identical and only the visit order differs.
impl DynamicAabbTree {
    /// Monotonic update counter recorded by a query view at bind time.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Bodies tracked by the proxy table (must equal the scene length for
    /// a query view to bind; anything else is the explicit stale-topology
    /// fallback).
    pub fn topology_len(&self) -> usize {
        self.proxies.len()
    }

    /// Whether `aabb` is usable as a query region or a prunable bound:
    /// no NaN components and `min <= max` per axis. Infinities (half-space
    /// planes) are queryable — plain comparisons handle them.
    pub fn aabb_is_queryable(aabb: &AABB) -> bool {
        !aabb.min.x.is_nan()
            && !aabb.min.y.is_nan()
            && !aabb.min.z.is_nan()
            && !aabb.max.x.is_nan()
            && !aabb.max.y.is_nan()
            && !aabb.max.z.is_nan()
            && aabb.min.x <= aabb.max.x
            && aabb.min.y <= aabb.max.y
            && aabb.min.z <= aabb.max.z
    }

    fn proxy_matches_body(&self, index: usize, body: &RigidBody) -> Option<AABB> {
        let proxy = self.proxies[index].as_ref()?;
        let want_static = body.body_type == BodyType::Static;
        if (proxy.kind == TreeKind::Static) != want_static {
            return None;
        }
        Some(proxy.fat)
    }

    fn fat_covers_base(fat: &AABB, base: &AABB) -> bool {
        !base.min.x.is_nan()
            && !base.min.y.is_nan()
            && !base.min.z.is_nan()
            && !base.max.x.is_nan()
            && !base.max.y.is_nan()
            && !base.max.z.is_nan()
            && base.min.x <= base.max.x
            && base.min.y <= base.max.y
            && base.min.z <= base.max.z
            && !fat.min.x.is_nan()
            && !fat.min.y.is_nan()
            && !fat.min.z.is_nan()
            && !fat.max.x.is_nan()
            && !fat.max.y.is_nan()
            && !fat.max.z.is_nan()
            && fat.min.x <= fat.max.x
            && fat.min.y <= fat.max.y
            && fat.min.z <= fat.max.z
            && fat.contains_aabb(base)
    }

    fn proxy_is_fresh(&self, index: usize, body: &RigidBody) -> bool {
        let Some(fat) = self.proxy_matches_body(index, body) else {
            return false;
        };
        let base = body.shape.aabb(body.position, body.orientation);
        Self::fat_covers_base(&fat, &base)
    }

    /// Whether all proxies match the current body slice.
    pub fn is_fresh_for(&self, bodies: &[RigidBody]) -> bool {
        (self.proxies.len() == bodies.len())
            && bodies
                .iter()
                .enumerate()
                .all(|(i, body)| self.proxy_is_fresh(i, body))
    }

    /// Collect every body whose fat AABB overlaps `target`, over both
    /// trees. Fat overlap is a superset of base overlap, so no true hit is
    /// ever pruned; the caller re-tests candidates exactly.
    pub fn query_aabb_into(&self, target: &AABB, out: &mut Vec<usize>) {
        self.static_tree.query(target, out);
        self.dynamic_tree.query(target, out);
    }

    fn ray_segment_aabb(origin: Vec3, direction: Vec3, max_dist: f32) -> AABB {
        let end = origin + direction * max_dist;
        AABB::new(origin.min(end), origin.max(end))
    }

    /// Collect candidate body indices overlapping a ray segment.
    pub fn query_ray_into(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_dist: f32,
        out: &mut Vec<usize>,
    ) {
        let segment = Self::ray_segment_aabb(origin, direction, max_dist);
        Self::ray_in_tree(
            &self.static_tree,
            origin,
            direction,
            max_dist,
            &segment,
            out,
        );
        Self::ray_in_tree(
            &self.dynamic_tree,
            origin,
            direction,
            max_dist,
            &segment,
            out,
        );
    }

    fn ray_in_tree(
        tree: &Tree,
        origin: Vec3,
        direction: Vec3,
        max_dist: f32,
        segment: &AABB,
        out: &mut Vec<usize>,
    ) {
        let Some(root) = tree.root else {
            return;
        };
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            let aabb = &tree.nodes[node].aabb;
            if !aabb.overlaps(segment) {
                continue;
            }
            if !ray_hits_aabb(origin, direction, aabb.min, aabb.max, max_dist) {
                continue;
            }
            match (tree.nodes[node].child1, tree.nodes[node].child2) {
                (Some(c1), Some(c2)) => {
                    // Closer-center child pops first: deterministic visit
                    // order (results do not depend on it — the caller sorts).
                    let d1 = (tree.nodes[c1].aabb.center() - origin).length_squared();
                    let d2 = (tree.nodes[c2].aabb.center() - origin).length_squared();
                    if d1 <= d2 {
                        stack.push(c2);
                        stack.push(c1);
                    } else {
                        stack.push(c1);
                        stack.push(c2);
                    }
                }
                _ => {
                    if let Some(body) = tree.nodes[node].body {
                        out.push(body);
                    }
                }
            }
        }
    }

    /// Closest-point traversal in the spirit of Box3D
    /// `b3DynamicTree_QueryClosest`: nodes are visited closest-first and a
    /// subtree is skipped once its fat-box distance exceeds the best
    /// distance so far (strict `>`: ties are kept so the caller's handle
    /// tie-break stays exact). `exact` maps a body index plus the current
    /// best to the new best; the traversal only prunes, all hit decisions
    /// stay with the caller.
    pub fn query_closest(
        &self,
        point: Vec3,
        best: &mut f32,
        mut exact: impl FnMut(usize, f32) -> f32,
    ) {
        Self::closest_in_tree(&self.static_tree, point, best, &mut exact);
        Self::closest_in_tree(&self.dynamic_tree, point, best, &mut exact);
    }

    fn closest_in_tree(
        tree: &Tree,
        point: Vec3,
        best: &mut f32,
        exact: &mut impl FnMut(usize, f32) -> f32,
    ) {
        let Some(root) = tree.root else {
            return;
        };
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if point_aabb_dist2(point, &tree.nodes[node].aabb) > *best {
                continue;
            }
            match (tree.nodes[node].child1, tree.nodes[node].child2) {
                (Some(c1), Some(c2)) => {
                    let d1 = point_aabb_dist2(point, &tree.nodes[c1].aabb);
                    let d2 = point_aabb_dist2(point, &tree.nodes[c2].aabb);
                    // Push farther first (pops closest-first); prune only
                    // strictly worse than best so distance ties survive for
                    // the caller's handle tie-break.
                    if d1 <= d2 {
                        if d2 <= *best {
                            stack.push(c2);
                        }
                        if d1 <= *best {
                            stack.push(c1);
                        }
                    } else {
                        if d1 <= *best {
                            stack.push(c1);
                        }
                        if d2 <= *best {
                            stack.push(c2);
                        }
                    }
                }
                _ => {
                    if let Some(body) = tree.nodes[node].body {
                        let current = *best;
                        *best = exact(body, current);
                    }
                }
            }
        }
    }
}

/// Slab test of a ray against one AABB for `t` in `[0, max_dist]`
/// (boundary-inclusive). A NaN bound fails open (`true`): pruning must
/// never drop a hit on degenerate input, only waste time on it.
fn ray_hits_aabb(origin: Vec3, direction: Vec3, min: Vec3, max: Vec3, max_dist: f32) -> bool {
    /// Parallel-axis tolerance, same band as the exact ray kernels.
    const PARALLEL_EPS: f32 = 1e-12;
    let mut near = 0.0f32;
    let mut far = max_dist;
    for (o, d, mn, mx) in [
        (origin.x, direction.x, min.x, max.x),
        (origin.y, direction.y, min.y, max.y),
        (origin.z, direction.z, min.z, max.z),
    ] {
        if d.abs() <= PARALLEL_EPS {
            if o < mn || o > mx {
                return false;
            }
            continue;
        }
        let (t0, t1) = if d > 0.0 {
            ((mn - o) / d, (mx - o) / d)
        } else {
            ((mx - o) / d, (mn - o) / d)
        };
        if t0.is_nan() || t1.is_nan() {
            // NaN bound: fail open, visit instead of prune.
            return true;
        }
        near = near.max(t0);
        far = far.min(t1);
        if near > far {
            return false;
        }
    }
    far >= 0.0 && near <= max_dist
}

/// Squared distance from a point to an AABB (0 inside). NaN bounds read as
/// infinity (fail open: the node is visited, never pruned).
fn point_aabb_dist2(point: Vec3, aabb: &AABB) -> f32 {
    let dx = (aabb.min.x - point.x).max(0.0).max(point.x - aabb.max.x);
    let dy = (aabb.min.y - point.y).max(0.0).max(point.y - aabb.max.y);
    let dz = (aabb.min.z - point.z).max(0.0).max(point.z - aabb.max.z);
    let d2 = dx * dx + dy * dy + dz * dz;
    if d2.is_nan() { f32::INFINITY } else { d2 }
}

impl DynamicAabbTree {
    /// Drop proxies whose body index fell off the end of the slice (a
    /// `swap_remove` upstream remapped/shrunk the body list).
    fn sync_proxies(&mut self, body_count: usize) {
        while self.proxies.len() > body_count {
            if let Some(proxy) = self.proxies.pop().flatten() {
                let tree = match proxy.kind {
                    TreeKind::Static => &mut self.static_tree,
                    TreeKind::Dynamic => &mut self.dynamic_tree,
                };
                tree.remove_leaf(proxy.node);
                tree.free_node(proxy.node);
            }
        }
    }

    /// Insert new bodies, re-insert escaped proxies into their own tree and
    /// migrate proxies whose body changed type. Returns the indices of every
    /// dynamic body, the dirty dynamic bodies needing a (re-)query, and
    /// whether the static set changed (new / flipped / moved statics force
    /// a full re-query, since unmoved dynamics would otherwise never be
    /// tested against them). Fats are built from swept boxes so every query
    fn classify_proxy_refresh(
        &self,
        i: usize,
        body: &RigidBody,
        swept_i: AABB,
    ) -> (ProxyRefreshAction, Option<(TreeKind, usize)>, bool, bool) {
        let filter = (body.is_trigger, body.collision_layer, body.collision_mask);
        let want_static = body.body_type == BodyType::Static;
        let Some(proxy) = self.proxies.get(i).and_then(|p| p.as_ref()) else {
            return (ProxyRefreshAction::Insert, None, want_static, true);
        };
        let (kind, node) = (proxy.kind, proxy.node);
        if (kind == TreeKind::Static) != want_static {
            return (
                ProxyRefreshAction::Flip,
                Some((kind, node)),
                want_static,
                true,
            );
        }
        let known = i < self.prev_swept.len() && i < self.prev_filter.len();
        let swept_same =
            known && self.prev_swept[i].min == swept_i.min && self.prev_swept[i].max == swept_i.max;
        let filter_same = known && self.prev_filter[i] == filter;
        let changed = !swept_same || !filter_same;
        let needs_refit = !proxy.fat.contains_aabb(&swept_i);
        (
            if needs_refit {
                ProxyRefreshAction::Refit
            } else {
                ProxyRefreshAction::Keep
            },
            Some((kind, node)),
            want_static,
            changed,
        )
    }

    fn flip_proxy_tree(
        &mut self,
        i: usize,
        old_kind: TreeKind,
        node: usize,
        body_type: BodyType,
        swept_i: AABB,
    ) {
        self.tree_of(old_kind).remove_leaf(node);
        self.tree_of(old_kind).free_node(node);
        self.proxies[i] = None;
        self.insert_new(i, body_type, Self::fat_aabb(swept_i));
    }

    fn set_proxy_fat(&mut self, i: usize, fat: AABB) {
        if let Some(proxy) = self.proxies[i].as_mut() {
            proxy.fat = fat;
            proxy.moved = true;
        }
    }

    fn refit_proxy(&mut self, i: usize, kind: TreeKind, node: usize, swept_i: AABB) {
        let fat = Self::fat_aabb(swept_i);
        self.set_proxy_fat(i, fat);
        let tree = self.tree_of(kind);
        tree.remove_leaf(node);
        tree.nodes[node].aabb = fat;
        tree.insert_leaf(node);
    }

    fn record_proxy_flags(
        i: usize,
        want_static: bool,
        changed: bool,
        out: &mut (Vec<usize>, Vec<usize>, bool),
    ) {
        if want_static {
            if changed {
                out.2 = true;
            }
        } else {
            out.0.push(i);
            if changed {
                out.1.push(i);
            }
        }
    }

    fn refresh_one_proxy(
        &mut self,
        i: usize,
        body: &RigidBody,
        swept_i: AABB,
        out: &mut (Vec<usize>, Vec<usize>, bool),
    ) {
        let (action, old, want_static, changed) = self.classify_proxy_refresh(i, body, swept_i);
        match (action, old) {
            (ProxyRefreshAction::Insert, _) => {
                self.insert_new(i, body.body_type, Self::fat_aabb(swept_i))
            }
            (ProxyRefreshAction::Flip, Some((kind, node))) => {
                self.flip_proxy_tree(i, kind, node, body.body_type, swept_i)
            }
            (ProxyRefreshAction::Refit, Some((kind, node))) => {
                self.refit_proxy(i, kind, node, swept_i)
            }
            _ => {}
        }
        Self::record_proxy_flags(i, want_static, changed, out);
    }

    fn publish_history(&mut self, bodies: &[RigidBody], swept: &[AABB]) {
        self.prev_swept.resize(
            bodies.len(),
            AABB {
                min: Vec3::ZERO,
                max: Vec3::ZERO,
            },
        );
        self.prev_filter.resize(bodies.len(), (false, 0, 0));
        for (i, body) in bodies.iter().enumerate() {
            self.prev_swept[i] = swept[i];
            self.prev_filter[i] = (body.is_trigger, body.collision_layer, body.collision_mask);
        }
    }

    fn refresh_proxies(
        &mut self,
        bodies: &[RigidBody],
        swept: &[AABB],
    ) -> (Vec<usize>, Vec<usize>, bool) {
        let mut out = (Vec::new(), Vec::new(), false);
        bodies.iter().enumerate().for_each(|(i, body)| {
            self.refresh_one_proxy(i, body, swept[i], &mut out);
        });
        self.publish_history(bodies, swept);
        out
    }

    fn insert_new(&mut self, i: usize, kind: BodyType, fat: AABB) {
        let is_static = kind == BodyType::Static;
        let tree = if is_static {
            &mut self.static_tree
        } else {
            &mut self.dynamic_tree
        };
        let node = tree.alloc_node(fat, Some(i), 0);
        tree.insert_leaf(node);
        let proxy = Proxy {
            kind: if is_static {
                TreeKind::Static
            } else {
                TreeKind::Dynamic
            },
            node,
            fat,
            moved: true,
        };
        if i >= self.proxies.len() {
            self.proxies.push(Some(proxy));
        } else {
            self.proxies[i] = Some(proxy);
        }
    }

    /// Query the given dynamic bodies against both trees and insert passing
    /// pairs into the persistent buffer (duplicates collapse in the set;
    /// `update` rebuilds the sorted contract vec from it).
    fn query_dynamic(&mut self, bodies: &[RigidBody], swept: &[AABB], dynamic: &[usize]) {
        for &a in dynamic {
            // Take the scratch buffer so the tree queries can borrow `self`
            // mutably; capacity is restored at the end of the iteration.
            let mut candidates = std::mem::take(&mut self.scratch);
            candidates.clear();
            let Some(fat) = self.proxies[a].as_ref().map(|p| p.fat) else {
                self.scratch = candidates;
                continue;
            };
            self.dynamic_tree.query(&fat, &mut candidates);
            self.static_tree.query(&fat, &mut candidates);
            for &b in &candidates {
                if a == b {
                    continue;
                }
                self.stats.pair_tests += 1;
                let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                if pair_allowed(bodies, swept, &mut self.stats, lo, hi) {
                    self.active_set.insert((lo, hi));
                }
            }
            self.scratch = candidates;
        }
    }
}

impl AABB {
    fn union_area(&self) -> f32 {
        let e = self.max - self.min;
        let (x, y, z) = (e.x.max(0.0), e.y.max(0.0), e.z.max(0.0));
        2.0 * (x * y + y * z + z * x)
    }

    fn union(&self, other: &AABB) -> AABB {
        AABB {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    /// Whether `other` is fully inside this (fat) box.
    fn contains_aabb(&self, other: &AABB) -> bool {
        other.min.x >= self.min.x
            && other.max.x <= self.max.x
            && other.min.y >= self.min.y
            && other.max.y <= self.max.y
            && other.min.z >= self.min.z
            && other.max.z <= self.max.z
    }
}

/// Whether the canonical pair `(first, second)` survives broadphase filtering:
/// mutual collision layers/masks, static-static skip (except triggers) and
/// final swept-AABB overlap. Mirrors `candidate_allowed` in `broadphase.rs`
/// but updates this backend's own stats.
fn pair_allowed(
    bodies: &[RigidBody],
    swept: &[AABB],
    stats: &mut BroadPhaseStats,
    first: usize,
    second: usize,
) -> bool {
    if !bodies[first].can_collide_with(&bodies[second]) {
        stats.filter_rejections += 1;
        return false;
    }
    if bodies[first].body_type == BodyType::Static
        && bodies[second].body_type == BodyType::Static
        && !bodies[first].is_trigger
        && !bodies[second].is_trigger
    {
        stats.static_static_skips += 1;
        return false;
    }
    if !swept[first].overlaps(&swept[second]) {
        stats.aabb_rejections += 1;
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::broadphase::{BroadPhaseBackend, BroadPhaseKind, swept_aabbs};

    fn scene() -> Vec<RigidBody> {
        vec![
            RigidBody::new_box(Vec3::ZERO, Vec3::splat(1.0), 0.0),
            RigidBody::new_sphere(Vec3::new(0.5, 0.0, 0.0), 0.75, 1.0),
            RigidBody::new_sphere(Vec3::new(4.0, 0.0, 0.0), 0.5, 1.0),
            RigidBody::new_box(Vec3::new(-4.0, 0.0, 0.0), Vec3::splat(0.5), 1.0),
            // Static floor: must NOT pair with other static bodies, but must
            // pair with every dynamic body overlapping it (exercises the
            // static-tree query path).
            RigidBody::new_box(Vec3::new(0.0, -10.0, 0.0), Vec3::splat(20.0), 0.0),
        ]
    }

    /// Brute-force oracle: every canonical pair whose swept AABBs overlap and
    /// that survives collision filtering. Independent of any backend, so it
    /// catches tree errors that a SAP comparison would mask (SAP itself drops
    /// pairs where a higher body index sorts earlier on the sweep axis).
    fn brute_force_pairs(bodies: &[RigidBody]) -> Vec<(usize, usize)> {
        let swept = swept_aabbs(bodies, 1.0 / 60.0, None);
        let mut pairs = Vec::new();
        for i in 0..bodies.len() {
            for j in (i + 1)..bodies.len() {
                if !bodies[i].can_collide_with(&bodies[j]) {
                    continue;
                }
                if bodies[i].body_type == BodyType::Static
                    && bodies[j].body_type == BodyType::Static
                    && !bodies[i].is_trigger
                    && !bodies[j].is_trigger
                {
                    continue;
                }
                if !swept[i].overlaps(&swept[j]) {
                    continue;
                }
                pairs.push((i, j));
            }
        }
        pairs.sort_unstable();
        pairs
    }

    #[test]
    fn dynamic_tree_matches_brute_force_oracle() {
        let bodies = scene();
        let mut tree = BroadPhaseBackend::new(BroadPhaseKind::DynamicAabbTree);
        tree.update(&bodies, 1.0 / 60.0, None);
        let mut tree_pairs = tree.active().to_vec();
        tree_pairs.sort_unstable();
        assert_eq!(tree_pairs, brute_force_pairs(&bodies));
    }

    fn moving_scene() -> Vec<RigidBody> {
        // A fast body (30 m/s covers 0.5 m per step) heading at a static
        // wall, plus a falling body and a fast-fast crossing pair. The wall
        // sits at base.min 0.8: inside the swept path (swept max ~0.95) but
        // outside any base-derived fat box (fat max 0.5), so a fat-only
        // query would silently drop pair (0, 1).
        let mut fast = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.4), 1.0);
        fast.velocity = Vec3::new(30.0, 0.0, 0.0);
        let wall = RigidBody::new_box(Vec3::new(1.2, 0.0, 0.0), Vec3::splat(0.4), 0.0);
        let mut falling = RigidBody::new_sphere(Vec3::new(-3.0, 5.0, 0.0), 0.5, 1.0);
        falling.velocity = Vec3::new(0.0, -20.0, 0.0);
        let mut left = RigidBody::new_sphere(Vec3::new(-6.0, 0.0, 0.0), 0.5, 1.0);
        left.velocity = Vec3::new(25.0, 0.0, 0.0);
        let mut right = RigidBody::new_sphere(Vec3::new(-4.0, 0.0, 0.0), 0.5, 1.0);
        right.velocity = Vec3::new(-25.0, 0.0, 0.0);
        vec![fast, wall, falling, left, right]
    }

    fn tree_pairs(bodies: &[RigidBody], sub_dt: f32) -> Vec<(usize, usize)> {
        let mut tree = BroadPhaseBackend::new(BroadPhaseKind::DynamicAabbTree);
        tree.update(bodies, sub_dt, None);
        let mut pairs = tree.active().to_vec();
        pairs.sort_unstable();
        pairs
    }

    #[test]
    fn dynamic_tree_matches_oracle_with_velocities() {
        let bodies = moving_scene();
        // Twice: persistence state must not change the contract, and output
        // must be deterministic across updates.
        assert_eq!(tree_pairs(&bodies, 1.0 / 60.0), brute_force_pairs(&bodies));
        assert_eq!(tree_pairs(&bodies, 1.0 / 60.0), brute_force_pairs(&bodies));
    }

    #[test]
    fn dynamic_tree_keeps_fast_body_pairs_past_the_old_fat_margin() {
        // 30 m/s * 1/60 s = 0.5 m of swept path: the wall at base.min 0.8 is
        // inside the swept path but outside any base-derived fat box.
        let bodies = moving_scene();
        assert!(tree_pairs(&bodies, 1.0 / 60.0).contains(&(0, 1)));
    }

    #[test]
    fn dynamic_tree_reinserts_teleported_static_proxies() {
        let mut bodies = scene();
        let mut tree = BroadPhaseBackend::new(BroadPhaseKind::DynamicAabbTree);
        tree.update(&bodies, 1.0 / 60.0, None);
        // Teleport the static floor (index 4) far away: stale fats must not
        // keep emitting its old pairs.
        bodies[4].position = Vec3::new(500.0, -10.0, 0.0);
        tree.update(&bodies, 1.0 / 60.0, None);
        let mut pairs = tree.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
        assert!(!pairs.iter().any(|&(a, b)| a == 4 || b == 4));
    }

    #[test]
    fn dynamic_tree_survives_static_dynamic_type_flips() {
        let mut bodies = scene();
        // Flip the floor to dynamic and back: no panic, pairs track the
        // oracle through the proxy migration.
        bodies[4] = RigidBody::new_box(Vec3::new(0.0, -10.0, 0.0), Vec3::splat(20.0), 1.0);
        let mut tree = BroadPhaseBackend::new(BroadPhaseKind::DynamicAabbTree);
        tree.update(&bodies, 1.0 / 60.0, None);
        let mut pairs = tree.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
        bodies[4] = RigidBody::new_box(Vec3::new(0.0, -10.0, 0.0), Vec3::splat(20.0), 0.0);
        tree.update(&bodies, 1.0 / 60.0, None);
        let mut pairs = tree.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
    }

    #[test]
    fn dynamic_tree_reports_new_pairs_after_a_move() {
        let mut bodies = scene();
        let mut tree = BroadPhaseBackend::new(BroadPhaseKind::DynamicAabbTree);
        tree.update(&bodies, 1.0 / 60.0, None);
        let mut first = tree.active().to_vec();
        first.sort_unstable();
        // Move a dynamic body into overlap with the far static floor.
        bodies[1].position = Vec3::new(0.0, -9.0, 0.0);
        tree.update(&bodies, 1.0 / 60.0, None);
        let mut second = tree.active().to_vec();
        second.sort_unstable();
        assert_ne!(first, second);
        assert!(second.contains(&(1, 4)));
    }

    /// Iterative max depth of a tree (explicit stack: a degenerate chain
    /// must not overflow the test thread while being measured).
    fn max_depth(tree: &Tree) -> usize {
        let Some(root) = tree.root else {
            return 0;
        };
        let mut deepest = 0usize;
        let mut stack = vec![(root, 0usize)];
        while let Some((node, depth)) = stack.pop() {
            deepest = deepest.max(depth);
            if let Some(c1) = tree.nodes[node].child1 {
                stack.push((c1, depth + 1));
            }
            if let Some(c2) = tree.nodes[node].child2 {
                stack.push((c2, depth + 1));
            }
        }
        deepest
    }

    fn grid_scene_2k() -> Vec<RigidBody> {
        // 2000 dynamic boxes in index order: the insertion pattern the
        // rotation-less tree serves worst.
        let mut bodies = Vec::with_capacity(2000);
        for i in 0..2000u32 {
            bodies.push(RigidBody::new_box(
                Vec3::new((i % 45) as f32 * 2.0, 1.0, (i / 45) as f32 * 2.0),
                Vec3::splat(0.4),
                1.0,
            ));
        }
        bodies
    }

    #[test]
    fn dynamic_tree_stays_bounded_under_grid_insertion_order() {
        let bodies = grid_scene_2k();
        let mut backend = DynamicAabbTree::new();
        backend.update(&bodies, 1.0 / 60.0, None);
        let depth = max_depth(&backend.dynamic_tree).max(max_depth(&backend.static_tree));
        assert!(
            depth <= 24,
            "dynamic tree degenerated to depth {depth} on 2000 grid bodies"
        );
        // Balanced or not, the contract must hold exactly.
        let mut pairs = backend.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
    }

    #[test]
    fn dynamic_tree_skips_fully_clean_updates() {
        let bodies = grid_scene_2k();
        let mut backend = DynamicAabbTree::new();
        backend.update(&bodies, 1.0 / 60.0, None);
        let first = backend.active().to_vec();
        backend.update(&bodies, 1.0 / 60.0, None);
        // Nothing moved: zero pair checks, identical pairs.
        assert_eq!(backend.stats().pair_tests, 0);
        assert_eq!(backend.active(), first.as_slice());
    }

    #[test]
    fn dynamic_tree_partial_updates_match_oracle() {
        let mut bodies = grid_scene_2k();
        let mut backend = DynamicAabbTree::new();
        backend.update(&bodies, 1.0 / 60.0, None);
        // Move three bodies (one into overlap, two across the grid).
        bodies[0].position = Vec3::new(2.0, 1.0, 0.0);
        bodies[100].position += Vec3::new(0.0, 3.0, 0.0);
        bodies[1000].position += Vec3::new(5.0, 0.0, 0.0);
        backend.update(&bodies, 1.0 / 60.0, None);
        let mut pairs = backend.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
        // Only the dirty bodies were queried — far below a full re-query of
        // all ~2000 dynamics.
        assert!(
            backend.stats().pair_tests < 2000,
            "partial update tested {} pairs",
            backend.stats().pair_tests
        );
    }

    #[test]
    fn dynamic_tree_tracks_filter_changes_without_motion() {
        let mut bodies = grid_scene_2k();
        // Overlap bodies 0 and 1 so they pair under default filters.
        bodies[1].position = Vec3::new(0.5, 1.0, 0.0);
        let mut backend = DynamicAabbTree::new();
        backend.update(&bodies, 1.0 / 60.0, None);
        let mut first = backend.active().to_vec();
        first.sort_unstable();
        assert!(first.contains(&(0, 1)));
        // Same poses, incompatible filters: the pair must vanish.
        bodies[0] = RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.4), 1.0)
            .with_collision_filter(0b0001, 0b0010);
        bodies[1] = RigidBody::new_box(Vec3::new(0.5, 1.0, 0.0), Vec3::splat(0.4), 1.0)
            .with_collision_filter(0b0100, 0b1000);
        backend.update(&bodies, 1.0 / 60.0, None);
        let mut pairs = backend.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
        assert!(!pairs.contains(&(0, 1)));
    }

    #[test]
    fn dynamic_tree_handles_add_and_swap_remove() {
        let mut bodies = grid_scene_2k();
        let mut backend = DynamicAabbTree::new();
        backend.update(&bodies, 1.0 / 60.0, None);
        bodies.push(RigidBody::new_box(
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::splat(0.4),
            1.0,
        ));
        backend.update(&bodies, 1.0 / 60.0, None);
        let mut pairs = backend.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
        // Engine-style removal remaps indices: the buffer must not alias.
        bodies.swap_remove(0);
        backend.update(&bodies, 1.0 / 60.0, None);
        let mut pairs = backend.active().to_vec();
        pairs.sort_unstable();
        assert_eq!(pairs, brute_force_pairs(&bodies));
    }
}
