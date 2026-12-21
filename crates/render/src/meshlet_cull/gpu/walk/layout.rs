//! The bindings of the walk's entries: their names in the kernel module,
//! their binding numbers and the storage and uniforms each entry binds.

use super::super::stage::{StorageBinding, UniformBinding};
use super::super::{PARAMS_BINDING, PARAMS_BYTES};
use super::plan::WALK_BYTES;

/// Entry counting the first pass's entries and sizing its dispatch.
pub(super) const ARGS_ENTRY: &str = "cs_main_meshlet_walk_args";
/// Entry of the walk's passes.
pub(super) const WALK_ENTRY: &str = "cs_main_meshlet_walk";
/// Entry of the pair pass into the lists.
pub(super) const PAIRS_ENTRY: &str = "cs_main_meshlet_pairs";
/// Entry of the pair pass with the first Hi-Z phase.
pub(super) const EARLY_ENTRY: &str = "cs_main_meshlet_pairs_early";
/// Entry of the pair pass into the triangle stream.
pub(super) const STREAM_ENTRY: &str = "cs_main_meshlet_pairs_stream";
/// Binding of the culler's args (the listed counts).
pub(super) const LISTED_BINDING: u32 = 3;
/// Binding of the meshlet bounds and LOD records.
pub(super) const BOUNDS_BINDING: u32 = 5;
/// Binding of the draw buffer.
pub(super) const DRAW_BINDING: u32 = 6;
/// Binding of the instance lists.
pub(super) const OUTPUT_BINDING: u32 = 7;
/// Binding of the pass records.
pub(super) const WALK_BINDING: u32 = 15;
/// Binding of the node records.
pub(super) const NODES_BINDING: u32 = 16;
/// Binding of the tree.
pub(super) const TREE_BINDING: u32 = 17;
/// Binding of the walk buffer.
pub(super) const WALKED_BINDING: u32 = 18;
/// Binding of the walk's counts.
pub(super) const COUNTS_BINDING: u32 = 19;
/// Binding of the dispatch args the walk entry grows for the passes of
/// the other parity (the args entry: for the even ones).
pub(super) const DISPATCH_BINDING: u32 = 20;
/// Binding of the pair pass's dispatch args.
pub(super) const PAIR_DISPATCH_BINDING: u32 = 21;
/// Uniforms of every walk entry: the level records and the pass records
/// (both at a dynamic offset).
pub(super) const UNIFORMS: [UniformBinding; 2] = [
    (PARAMS_BINDING, true, PARAMS_BYTES),
    (WALK_BINDING, true, WALK_BYTES),
];
/// Storage bindings of the args entry: the culler's args, the tree (the
/// seed count), the walk's counts, the dispatch args.
pub(super) const ARGS_STORAGE: [StorageBinding; 4] = [
    (LISTED_BINDING, false),
    (TREE_BINDING, false),
    (COUNTS_BINDING, true),
    (DISPATCH_BINDING, true),
];
/// Storage bindings of the walk entry: records, visible slots, bounds,
/// nodes, tree, walk buffer, walk's counts, both dispatch args.
pub(super) const WALK_STORAGE: [StorageBinding; 9] = [
    (1, false),
    (2, false),
    (BOUNDS_BINDING, false),
    (NODES_BINDING, false),
    (TREE_BINDING, false),
    (WALKED_BINDING, true),
    (COUNTS_BINDING, true),
    (DISPATCH_BINDING, true),
    (PAIR_DISPATCH_BINDING, true),
];
/// Storage bindings of the pair entry: records, bounds, draw buffer,
/// lists, walk buffer, walk's counts (the entries only read the last two,
/// but the shared module declares them read-write for the walk entry).
pub(super) const PAIRS_STORAGE: [StorageBinding; 6] = [
    (1, false),
    (BOUNDS_BINDING, false),
    (DRAW_BINDING, true),
    (OUTPUT_BINDING, true),
    (WALKED_BINDING, true),
    (COUNTS_BINDING, true),
];
