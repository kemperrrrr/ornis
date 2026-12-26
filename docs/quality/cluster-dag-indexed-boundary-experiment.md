# Indexed-boundary DAG experiment

This is a bounded offline experiment, not a renderer path.
The existing grouping welds vertices by position and locks vertices shared
between groups or on the welded open source rim. The new diagnostic classifies
recorded reductions by invalid before/after indexed boundaries versus changed
boundaries, and separately checks whether changed directed edge multisets still
match bitwise in position, or in position plus raw joint/weight arrays. A match
is not proof of welding correctness or equality after arbitrary skinning; a
mismatch can include valid equivalent skinning with permuted influences.

The opt-in experimental builder locks endpoints of each exact indexed group
boundary, then refuses any replacement whose oriented indexed boundary differs
or is invalid. It retains original source-vertex indices; for one immutable
primitive, the same index refers to the same input joints and weights. It does
not inspect or optimize skinning weights and does not establish equivalence
between different indices or primitives. Rejecting a group keeps its input
clusters. Ordinary builders and strict `Certified -> Source` selection are
unchanged. Exact boundaries do not establish preservation of closed components,
interior geometry, absence of folds, GPU correctness, or screen-space error.

A synthetic cube-sphere test requires accepted reductions, checks every
accepted group's oriented indexed boundary after meshlet splitting, and checks
its cuts' provenance. The release comparison and its stopping result are below. No M1 performance
claim is made from shared CI timings.


## Baseline: what changed at the rejected boundaries

Release study job `160244133090`, Quality run `51832401745`, commit
`148ab25a0a9b91da39a30f3d29c984388a90c176`, on a shared Linux runner,
compared both builders using the same fixtures, 16 Mannequin and Fox poses,
5 Rigged Figure poses, and budgets 0.5%, 1%, 2% and 5% of model extent.
The synthetic test and both research runs passed. Groups below are individual
successful reductions, independent of the number of poses.

| Primitive | groups | exact indexed boundaries | invalid before / after | changed | changed but same directed position / skin edge multiset |
|---|---:|---:|---:|---:|---:|
| Mannequin p0 | 186 | 153 | 1 / 0 | 32 | 0 / 0 |
| Mannequin p1 | 125 | 14 | 0 / 0 | 111 | 0 / 0 |
| Fox p0 | 0 | 0 | 0 / 0 | 0 | 0 / 0 |
| Rigged Figure p0 | 1 | 0 | 0 / 0 | 1 | 0 / 0 |

Here same-skin means exact position bits and raw joint/weight array bits, not
canonical equivalence. None of the changed groups was merely a replacement by
the same directed edge multiset at identical positions; this does **not**
exclude skinning mismatches elsewhere. In the first changed Mannequin p0
reduction, 8 boundary edges disappeared and 4 appeared; 4 formerly boundary
vertices no longer occurred in its output. For p1 the counts were 42, 20 and
22. In the Rigged Figure group they were 188, 62 and 126. None of these
removed vertices had an output vertex at the identical position, so these
representative failures are not just renumbering split vertices. This evidence
does not establish which lock or collapse decision caused each change, or
prove that a rendered crack would occur. The grouping/lock uses welded
positions whereas the audit treats indexed seams as open; they are different
conditions.

## Prototype result and stopping decision

All recorded experimental reductions passed the exact indexed boundary audit:
174/174 on Mannequin p0, 69/69 on p1, and zero reductions on Fox and Rigged
Figure. Every source-to-leaf multiset and candidate frontier passed. The
prototype conservatively refused Rigged Figure's former 128-triangle
replacement, leaving it at 256 triangles. This is a cost of the experiment,
not proof the original replacement was unsafe.

The stopping target **was met as a diagnostic, not a safety certificate**:
Mannequin p1's near candidate has 4,272 triangles instead of 8,012
(46.7% fewer), uses 30 reductions, contains levels `{0,1}`, and passes the
indexed group audit and the earlier one-pose position-edge audit in all 16
poses. Mannequin p0 stays Source under the same hypothetical selection; the
combined model would have 10,004 instead of 13,744 triangles (27.2% fewer).
At a 2% or 5% extent budget `trace_only` chooses `[Source, Cut(0)]` in all
16 poses; at 1% it does so in 6/16 and at 0.5% in 0/16. Normal guarded
experimental selection still chooses Source for both primitives because the
candidate is mixed-level, and `Certified` always chooses Source.

For that p1 candidate, across 16 CPU poses the largest sampled f64 distance
in either direction was `0.004201735` object units (about 0.216% of the
`1.944454` model extent); sampling is not a global bound. The largest full
outward witness was `0.024266123` (about 1.248% of extent), conditional on
the floating-point assumptions of the previous study and only for the
already computed f32 CPU positions. The cheap witness was much looser:
at least `0.813838809` in one direction for every pose, far above the 2%
budget (`0.03888908`); it would not accept this cut. These values do not
certify skinning, GPU, or screen-space error.

At the 2% *hypothetical* choice, the diagnostic examined 813 cluster pairs and
336 material pairs in each Mannequin pose and reported zero gaps and zero raw
or material boundary delta. This is a sampled/heuristic check, not a proof of
coverage, continuity, or absence of missing closed components and folds. Fox
and Rigged Figure only selected source-identical cuts. We stop this experiment
here rather than keep tuning until a desired answer appears.

To reproduce the comparative fixture run with the project's Rust toolchain:

```sh
cargo test --locked --release -p ornis-app --test cluster_dag_skinning \
  expanded_pose_study -- --ignored --nocapture
ORNIS_INDEXED_EXPERIMENT=1 cargo test --locked --release -p ornis-app \
  --test cluster_dag_skinning expanded_pose_study -- --ignored --nocapture
```
