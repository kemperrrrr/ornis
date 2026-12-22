//! The bindings of the walk's entries: their names in the kernel module,
//! their binding numbers and the storage and uniforms each entry binds.

use super::super::stage::{StorageBinding, UniformBinding};
use super::super::{PARAMS_BINDING, PARAMS_BYTES};
use super::plan::WALK_BYTES;

/// Entry counting the first pass's entries and sizing its dispatch.
pub(super) const ARGS_ENTRY: &str = "cs_main_meshlet_walk_args";
/// Entry of the walk's passes with a pair pass to follow: they append the
/// pairs.
pub(super) const WALK_ENTRY: &str = "cs_main_meshlet_walk";
/// Entry of the walk's passes into the lists: they test the pairs and
/// append to the lists themselves, with no pair pass.
pub(super) const DRAW_WALK_ENTRY: &str = "cs_main_meshlet_walk_draw";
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
/// Binding of the walk buffer (the hierarchy, the pairs, the queue
/// regions).
pub(super) const WALKED_BINDING: u32 = 18;
/// Binding of the walk's counts, then the pair pass's dispatch args (the
/// walk entries).
pub(super) const COUNTS_BINDING: u32 = 19;
/// Binding of the dispatch args the walk entry grows for the passes of
/// the other parity (the args entry: for the even ones).
pub(super) const DISPATCH_BINDING: u32 = 20;
/// Binding of the walk's counts, read-only (the pair entries: the pair
/// pass is dispatched from the same buffer).
pub(super) const PAIR_COUNTS_BINDING: u32 = 22;
/// Uniforms of every walk entry: the level records and the pass records
/// (both at a dynamic offset).
pub(super) const UNIFORMS: [UniformBinding; 2] = [
    (PARAMS_BINDING, true, PARAMS_BYTES),
    (WALK_BINDING, true, WALK_BYTES),
];
/// Storage bindings of the args entry: the culler's args, the walk buffer
/// (the seed count), the walk's counts, the dispatch args.
pub(super) const ARGS_STORAGE: [StorageBinding; 4] = [
    (LISTED_BINDING, false),
    (WALKED_BINDING, true),
    (COUNTS_BINDING, true),
    (DISPATCH_BINDING, true),
];
/// Storage bindings of the walk entry: records, visible slots, bounds,
/// walk buffer, walk's counts (with the pair pass's dispatch args), the
/// other parity's dispatch args.
pub(super) const WALK_STORAGE: [StorageBinding; 6] = [
    (1, false),
    (2, false),
    (BOUNDS_BINDING, false),
    (WALKED_BINDING, true),
    (COUNTS_BINDING, true),
    (DISPATCH_BINDING, true),
];
/// Storage bindings of the drawing walk entry: the walk entry's and the
/// draw buffer and lists — the eight a stage may bind, as the hierarchy
/// sits in the walk buffer.
pub(super) const DRAW_WALK_STORAGE: [StorageBinding; 8] = [
    (1, false),
    (2, false),
    (BOUNDS_BINDING, false),
    (DRAW_BINDING, true),
    (OUTPUT_BINDING, true),
    (WALKED_BINDING, true),
    (COUNTS_BINDING, true),
    (DISPATCH_BINDING, true),
];
/// Storage bindings shared by the pair entries: records, bounds, draw
/// buffer, lists, walk buffer (the entries only read it, but the shared
/// module declares it read-write for the walk entry), walk's counts
/// (read-only, as the pass is dispatched from their buffer).
pub(super) const PAIRS_STORAGE: [StorageBinding; 6] = [
    (1, false),
    (BOUNDS_BINDING, false),
    (DRAW_BINDING, true),
    (OUTPUT_BINDING, true),
    (WALKED_BINDING, true),
    (PAIR_COUNTS_BINDING, false),
];
