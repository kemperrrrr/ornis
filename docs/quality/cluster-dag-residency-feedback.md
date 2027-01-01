# Residency streaming driven by GPU feedback (#385)

This is a **design note**: the CPU-side streaming it builds on is in
`master`, nothing new was implemented for it here. It states what the
current pool does, why its demand is a CPU guess, and the three steps that
turn it into "the GPU asks for the pages it needs".

## What exists today

* `crates/assets/src/cluster_dag/residency.rs`
  * `demand(dag, views)` — the clusters a frame *may* draw: every cluster
    whose own error can show at `threshold · (1 + DEMAND_MARGIN)` and whose
    parent's error can still show at `threshold · (1 − DEMAND_MARGIN)`
    (`DEMAND_MARGIN` = 25 %). A superset of `ClusterDag::select`'s cut, by
    construction, so a host that loads all of it before culling never draws
    through a cluster that is not resident.
  * `ResidencyTracker` — the resident set under a byte budget: `update`
    touches the demand, loads what fits, evicts least-recently-demanded
    non-demanded clusters, and reports the rest `unmet` (the caller must
    fall back, never leave a hole).
  * `ResidencyPlan { load, evict, unmet }` — the recipe: evict first, then
    load.
  * `PayloadSource` — the payload's home: `Memory`, or a `File` with a
    header (magic, version, word count, checksum) validated whole at open,
    written through a temporary sibling; the file source reads a cluster's
    word range on demand.
* `crates/render/src/renderer/meshlet_draw/share/pool.rs` — `ClusterPool`:
  fixed word capacity, best-fit allocation, neighbours merged on release.
* `crates/render/src/renderer/meshlet_draw/share/load.rs` —
  `load_shared_cluster{,_words}` writes a cluster's indices into its slot
  and patches the draw template's `first_index`; `evict_shared_cluster`;
  `shared_cluster_resident`; `shared_pool_used_words`.
* `crates/shell/src/native_viewport/frame/pool.rs` — the host: per frame it
  computes the widened demand of the applied instances (per-instance
  object-space eye, uniform scale required), calls the tracker, executes the
  plan (evict, then load, the file read synchronous inside the call), and
  *then* prepares the indirect batch. Any miss — unmet demand, a
  non-uniformly scaled instance, a load that does not take, the pool's word
  count disagreeing with the tracker — gives the pool up **for the rest of
  the session** (`fallback_full_pool` clears the state and arms the sphere's
  DAG whole): a non-resident cluster must never reach the draw
  (`ORNIS_MESHLET_POOL_BYTES`, `ORNIS_MESHLET_POOL_FILE`).

## The gap the issue names

The pages are asked for by the **CPU**, from its own cut estimate, before
the GPU culls. Three consequences:

1. **Over-fetch.** The 25 % widening is there because the GPU's pair test
   leans toward keeping a cluster within rounding of the threshold
   (`KEEP_BAND`, `ROUNDING`, `SNAP_SLACK`). Widening is the price of
   correctness: the pool loads clusters the cut ends up rejecting, and the
   budget pays for them.
2. **Eviction on a guess.** LRU ticks come from the widened demand, so a
   cluster that the GPU never drew still holds a page warm while one the GPU
   did draw can be evicted.
3. **No page fault.** The kernel does not know what is resident. A cluster
   whose payload was evicted still has a draw template pointing at its last
   slot — now someone else's indices. The only guard is "load all demand
   first", which is why unsatisfiable demand falls back to the whole DAG
   (once, for the session) instead of drawing the cut with a coarser
   substitution.

Nanite's shape is the other way round: a page table the GPU consults, a
request stream the GPU appends to, and a fallback that draws the parent
when the fine page is missing. Getting there is three steps.

## Step 1 — consume the GPU's cut as feedback (host-only, no shader)

The GPU already records every cluster it drew: for a DAG geometry, meshlet
`i` is cluster `i` (`crates/render/src/meshlet_cull/dag.rs`,
`cluster_dag_meshlets`), and the culling writes one draw record per meshlet
whose `instance_count` is zero exactly when no listed instance kept it
(`MeshletSnapshot::draws`, `crates/render/src/meshlet_cull/gpu/snapshot.rs`).

So the *drawn cluster set* is derivable from a readback that already exists
in test form (`Renderer3D::read_meshlet_snapshot`, `test-util`). Step 1:

* a non-test readback of the draws (one small buffer copy, one frame late,
  no stall — the existing `KeptReadback` shows the shape:
  `crates/render/src/meshlet_cull/gpu/readback.rs`);
* `ResidencyTracker::update` gains a `touched: &[u32]` argument (or a
  `touch` method) so LRU ticks follow the GPU's cut, while `load` keeps the
  widened demand as the *prefetch* set;
* the shell keeps its "load all demand first" rule until step 2, so
  correctness does not move; only the eviction order and the prefetch
  priority sharpen.

That alone removes consequence 2 and half of 1, and it is testable with a
unit test on the tracker (`touch` reorders eviction) plus a device gate that
the drawn set read back equals the reference cut's (the parity tests already
compare `MeshletSnapshot` against `crate::meshlet_cull::reference`).

## Step 2 — let the GPU skip what is not resident (kernel)

Two new bindings for the culling kernel:

| binding | content | writer |
|---|---|---|
| resident bitset | `array<atomic<u32>>`, one bit per cluster | host, on every load/evict (`load_cluster_words` / `evict_shared_cluster`) |
| feedback ring | `count` word + `room` cluster words, `atomicAdd` per request | kernel |

The pair test (`crates/gpu-meshlet-cull/src/lib.rs`, the LOD-cut part, and
`walk.rs`) then treats a cluster whose bit is clear as *not drawable*: it
does not list it and appends its index to the feedback ring. The substitution
that keeps the frame whole has to be **per group, not per cluster**, and it
overrides the error test rather than following it:

* a *group* is one parent cluster and the children a `reduce::merge` produced
  from it (`ClusterDag::parent_group`, `producer`); the kernel needs its
  membership uploaded (one `u32` count + a range into a member table — the
  same shape as the BVH's leaf ranges, `GpuBvh`);
* the cut **descends** into a group (finer) only if *every* member is
  resident; a group with any non-resident member is not entered at all;
* the cluster standing for a withheld group is that group's parent, and it is
  listed **even though its own error is above the threshold** — that is the
  point of a fallback. Residency wins over error: the error test says the
  parent is too coarse, residency says a coarse cluster is the only drawable
  thing there. Read as "the finest **fully resident** cut the error test
  would accept, else the coarser one", the rule is total — whereas "descend
  unless the cluster is non-resident, and let the parent fail the same error
  test too" leaves a hole, because the parent's error is by construction the
  one above the threshold;
* because the switch is per group, a group never contributes half of its
  members: no overlaps (a cluster and its parent both listed) and no cracks
  (a subset of a group's children) — the cut is a partition of the mesh
  either way, just a coarser one where pages are missing.

The guarantee this rests on is that **the root is always resident**: a cluster
is only withheld when its group is broken, and the recursion up the tree ends
at the DAG's root clusters, so the loader must pin them (root pages are not
evictable; an evicted root shows up as a hole, not as a coarser frame).
Everything else may be evicted — the worst case is a frame at a coarser cut
that climbs back once the page lands.

The ring is also what closes the loop: with the group rule above, a withheld
group re-lists itself frame after frame until its page arrives, so quality
recovers without the host tracking which request it drained.

Step 2 needs the ring consumed: `queue.map_async` or a readback copy,
one frame of latency (the request the GPU makes in frame *n* is resident for
frame *n+1*), and the ring's room is clamped like the deferred pairs' room
(`occlusion.rs`'s `PAIR_WORDS` pattern: past the room, err toward drawing —
here: toward the request being made again).

## Step 3 — posed DAGs and the demand's own assumptions

`demand` reads `dag.lods`, the **bind** records
(`crates/assets/src/cluster_dag/residency.rs`). A DAG whose GPU records were
posed (`MeshletGeometry::of_cluster_dag_posed`, `ClusterDag::posed_lods`) is
selected from posed errors, so the widened bind demand no longer provably
covers the GPU's cut. Today that cannot bite, because the paged share and
the posed share do not meet: `entry_eligible`
(`crates/render/src/renderer/meshlet_draw/entry.rs`) refuses a paged share
(`shared.pool.is_none()`), and the only armed pool is the static sphere
(`arm_sphere_paged_meshlet_culling`). It will bite the day an animated mesh
is streamed. Options: demand from the posed records (the host has them in
`set_shared_cluster_dag_posed`), or — better — let step 2's feedback be the
only demand, with the widened set demoted to a prefetch hint. That is the
point at which "the GPU decides which pages exist" is actually true.

## Budget and bookkeeping notes

* The pool is a fixed word capacity (`paged_pool(budget_bytes)`); a cluster
  larger than the budget is `unmet` forever — the tracker reports it, and
  the shell falls back whole. A future selection rule should prefer the
  parent group's clusters for such a cluster instead.
* Reads are synchronous (`PayloadSource::words` seeks and reads under the
  source mutex, in the frame). A feedback-driven loop that loads tens of
  clusters per frame therefore needs either a prefetch thread or a frame
  budget on the number of loads, else the frame time inherits the disk.
  The tracker's plan is the natural place to cap it (`ResidencyPlan::load`
  truncated, the rest carried to the next frame — `unmet` must then not be
  reported for what was merely deferred, or the shell falls back whole).
* Eviction is only correct against the *current* frame's cut: evicting a
  cluster that frame *n+1* keeps re-requests it one frame later. A minimum
  residency age (one or two ticks) is the cheap guard; the tracker's
  `last_used` already carries the ticks.

## Gates

1. **Tracker unit tests** (`crates/assets/src/cluster_dag/tests/residency.rs`
   exists): touch-driven eviction, deferred loads, age guard.
2. **Device gate, no holes**: with a budget smaller than the demand, the
   drawn set read back from the GPU contains only resident clusters and the
   frame's image equals the whole-DAG fallback's (the existing posed/entry
   gates show the shape of such a comparison).
3. **Convergence**: with a budget that fits the steady-state cut, the
   resident set reaches the cut within N frames (no oscillation), measured
   with the instrumentation the tracker already exposes
   (`resident_bytes`, `unmet`).
4. **Frame A/B arm** (`dag_paged`, reported like the `entry` scene): bytes
   resident, loads per frame, unmet frames, g-buffer time — macOS and
   lavapipe both, so a win on one adapter and a loss on the other is
   visible instead of assumed.

## Order of work

1. Feedback readback + `touch` (host, no shader, no artifact churn).
2. Resident bitset + ring + parent-group fallback (kernel; new artifacts).
3. Posed demand or feedback-only demand; prefetch budgeting.
4. Animated streaming (posed + paged), which is step 3 of
   `cluster-dag-animated-completeness.md`.
