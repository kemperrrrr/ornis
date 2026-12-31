# DAG-LOD for animated meshes: what is complete, what is not (#385)

An **assessment**, grounded in the code as it stands on `master` (the
docs of the epic are behind the code in places, so each claim below names
the file that carries it). It answers one question: if an animated, skinned
mesh with a cluster DAG is on screen, how much of the Nanite-shaped
machinery is actually there, and what still has to be built?

## What is there

| piece | where | state |
|---|---|---|
| skinning-aware DAG build | `crates/assets/src/cluster_dag` (`DagAttributes { normals, uvs, skin }`, `DagSkin`, `reduce`) | done: locks across joint boundaries, weights as attributes, fail-closed on invalid lanes (`docs/quality/cluster-dag-skinning.md`) |
| posed bounds | `ClusterDag::posed_spheres`, `posed_bvh_spheres{,_from}` (`cluster_dag/refit.rs`) | done: per-joint bind boxes transformed by the palette, unioned, padded; fail-closed on non-finite lanes, joints past the palette, weight sums at the runtime's normalization threshold, overflow |
| posed LOD errors | `ClusterDag::posed_lods` (`cluster_dag/refit/errors.rs`) | done: the group's deviation recomputed against the **posed** geometry (posed member vertex → nearest posed triangle of the produced clusters), accumulated in topological order; own and parent spheres and errors per cluster; `posed_node_lods` refits the BVH's LOD spheres |
| posed upload | `MeshletGeometry::of_cluster_dag_posed` (`crates/render/src/meshlet_cull/dag.rs`) | done: LOD records and the posed BVH uploaded whole, so the GPU cut (pair test or hierarchy walk) follows the pose |
| host refresh | `refresh_entry_cluster_dags` (`crates/render/src/renderer/meshes.rs`), `set_shared_cluster_dag_posed` | done: per frame, per staged entry with a host palette, the shared records are re-uploaded posed; an unchanged pose refits nothing (`RefreshedPose` compare); a refused refit drops the share rather than cull by stale bounds |
| posed + paged | `share_meshlets_posed` (`meshlet_draw/share.rs`) | done: a posed re-share with the same topology keeps the pool, so resident clusters stay resident under new bounds |
| culling under the pose | `crates/render/src/meshlet_cull/{gpu,dag}/` | done: the culler's bounds come from the geometry it was staged with — i.e. the posed records |
| entry draws | `meshlet_draw/entry.rs` | done, opt-in: an entry draws its kept meshlets, with the posed-current filter refusing entries whose pose the shared records do not stand for |

So "animated DAG-LOD" is not the gap. The gap is the **coverage of the
pose model**: which deformations the records can express, how many poses a
shared mesh can carry, and what a per-frame refit costs.

## The gaps, in the order they bite

### 1. Morph targets are outside the bound (under-bounds, i.e. wrong pixels)

`DagAttributes` carries normals, uvs and skin lanes — no morph. The runtime
does deform with morphs: `render_morph_prepass`
(`crates/render/src/renderer/meshes.rs`) writes the morphed bind rows before
`vs_main_skinned` blends them. `entry_pose` only reads
`entry.vertices`' bind positions and the palette, so the posed bounds and
posed errors describe skinning alone.

A morph target that moves vertices outside the union of the bind boxes the
cluster's joints bound makes `posed_spheres` an under-bound: the culler
drops a visible cluster, and the frame loses triangles. The DAG-build
conservatism does not cover it either — the build locks and simplifies the
bind mesh, and morphs are simply not part of its error.

Next step: extend `DagAttributes` with per-target deltas (or a per-vertex
morph-displacement bound), include `bind + Σ w_t · delta_t` in
`refit.rs`/`refit/errors.rs` (the same convex-combination argument extends:
the sum is affine in the weights, so bounding by the box of the extreme
combinations keeps the argument), and refuse (fail-closed) an entry whose
morph weights come from a stage the host cannot read — the same shape as
`entry_pose`'s "the pose is not bind".

### 2. One pose per shared mesh (the crowd case falls back whole)

The records live in the *share*, one set per mesh
(`SharedMeshlets.geometry`); the refresh loop re-uploads them for each
staged entry whose pose differs from the current one. With `N` entries of
one mesh and `N` different poses, frame time pays up to `N` refits and
uploads in the staging order, and only the last one's pose stands: every
other entry fails `entry_dag_current` and draws whole. A crowd of one
character mesh — the most common animated case — therefore gets the DAG path
on exactly one instance.

The entry scene of the frame A/B hides this: all 256 entries share the
identity palette.

Next steps, cheapest first:

* **instance-invariant bounds** (the honest intermediate): a bound and an
  error valid for *every* pose in the clip's envelope — the union of the
  bind boxes under each joint's motion range, or a precomputed conservative
  bound per cluster. Selection then no longer depends on the pose at all,
  which is weaker (a coarse cut for a bending limb) but correct for any
  pose and free per frame. It also removes the refit from the frame path
  entirely.
* **per-instance records**: the culler's records indexed per (instance,
  cluster) instead of per cluster — a multiplication of the record buffer by
  the instance count, and the refit/upload becomes per instance. This is
  what the entry path actually needs to be a general path.
* **GPU refit**: a compute kernel that, per instance, transforms each
  cluster's per-joint bind boxes by that instance's palette, unions them and
  computes the posed error — the per-cluster joint→box table uploaded once,
  so the per-frame CPU work (below) disappears and the records live per
  instance in a storage buffer. This is the shape that scales; it needs a
  new artifact and the `refit.rs` arithmetic ported to the DSL.

### 3. The refit's cost is not negligible

`posed_group_errors` is, per group, "every posed member vertex against every
posed triangle the group produced". For a mesh of `V` vertices and `T`
triangles that is on the order of `Σ_groups (V_members · T_produced)`, i.e.
close to quadratic in the cluster counts of a level, in `f32`, on the CPU,
inside the staging pass. `posed_spheres` adds `V` palette blends.

The entry scene's palettes are static, so the frame A/B never pays it; a
real animated crowd pays it per pose change (per mesh per frame). Before
this can be on by default for animated content, either the error metric
moves to the GPU or it is replaced by the envelope bound of §2, which is
computed once per clip rather than once per frame.

### 4. Posed demand versus the resident set

`demand()` (`crates/assets/src/cluster_dag/residency.rs`) reads `dag.lods`,
the **bind** records. A posed DAG selects from posed errors, so the
"widened bind demand is a superset of the cut" argument does not carry.
Today the two do not meet — `entry_eligible` refuses a paged share, and the
armed pool is the static sphere — so nothing is wrong yet, but a streamed
animated mesh would draw through non-resident clusters. See
`cluster-dag-residency-feedback.md`, step 3.

### 5. Cut stability under animation (popping)

The GPU pair test leans toward keeping within `KEEP_BAND`
(`crates/gpu-cluster-lod/src/lib.rs`, 2⁻¹⁸ in LOD-scale units), which makes
the *same* view's decision reproducible, but nothing damps a cluster's
error crossing the threshold between frames as the pose changes: a limb
bending breaks the cut and clusters flip in and out. There is no
temporal hysteresis, no geomorph/skinned-transition, and no per-frame
stability gate. For animation this is a visual artifact class the static
scenes cannot show.

Next step: hysteresis on the per-cluster decision (a keep band around the
threshold that widens with the previous frame's verdict — needing one byte
of previous-cut state per cluster), or geomorphing the introduced triangles
towards their parent surface (a much larger change; Nanite's answer).

### 6. Narrower, but worth stating

* The skinning contract is **normalized linear blend** with at most four
  lanes per vertex (`layer`/`canonical_staged_weights`): dual-quaternion or
  custom skinning would invalidate the box argument, and the refit fails
  closed rather than guess — correct, but it means "any skinning" is not
  supported.
* Views assume **uniform instance scale** (`DagView`, `meshlet_lod_scale`,
  and the culler's largest-column radius): a non-uniformly scaled animated
  instance gets a cut computed from a projected error that is off by the
  scale ratio.
* The shared records' refresh is per mesh; a mesh cache rewrite (same
  buffers, moved positions) is detected (`RefreshedPose.positions`) and
  refit — fine — but a *different* mesh in the same cache slot ends the
  registration, so an animated LOD chain that swaps meshes per level is not
  modelled.
* The research probes (`cluster-dag-pose-selection.md`,
  `cluster-dag-conservative-followup.md`, `cluster-dag-animated-quality.md`,
  in `docs/quality/`) are CPU experiments with fixture poses: they are not
  gates of the production path and do not certify it.

## What a "complete" animated DAG-LOD would need, as a checklist

1. Morph deltas in the DAG attributes and in the posed bound/error.
2. A per-instance pose model (envelope bound first, per-instance records or
   a GPU refit after).
3. A refit budget: measured on a scene with `N` animated instances of one
   mesh and `N` distinct poses — the frame A/B `entry` scene with a
   per-entry phase-shifted palette would show the cliff immediately.
4. Residency demand that follows the posed cut.
5. Cut stability across frames (hysteresis at least).
6. A gate that pins the interesting case rather than the identity palette:
   two entries of one mesh with *different* poses must both keep the DAG
   path (today the second falls back whole — a test would have caught it).

Item 6 is the cheapest and the most informative: it fails today, and it
turns the §2 limitation into a gate instead of a paragraph.
