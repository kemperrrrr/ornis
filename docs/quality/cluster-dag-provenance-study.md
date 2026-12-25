# DAG frontier provenance and indexed replacement boundaries

Research in progress. `ClusterDag::build_with_provenance` is an explicit
opt-in build that returns a normal DAG and a separate chronological trace of
each successful reduction's input cluster indices and contiguous output
range. The ordinary build does not allocate a trace. Tests compare both DAGs
for equality. The trace belongs only to the build that returned it; it has no
identity binding and must not be reused with a different or mutated DAG.

The validator first checks that the chronological groups rewrite the active
frontier: each input exists exactly once and is currently active; each
nonempty output range is new, contiguous, in range and all clusters have a
recorded origin. It then expands a selected cut backwards. Every used output
group must be present in full, not partially or alongside its inputs; after
all rewrites, precisely all level-zero clusters must remain. Malformed
traces, duplicate selected indices, partial groups, absent leaves and invalid
indices fail closed. A small overlapping-group example tests every one of
its 256 possible subsets. Stuck clusters can persist into later groups; the
algorithm does not infer parentage from matching floating-point spheres.

The fixture now also compares the oriented multiset of indexed triangles in
the recorded source leaves with the original primitive's index buffer,
including duplicates and winding (up to cyclic rotation). This check is
fail-closed on an empty source or invalid index-buffer length. It avoids
positional welding, but presumes both inputs refer to the same immutable
primitive and skinning attributes; it is not a geometric or GPU certificate.
A subsequent release run (`160158959653`, commit `d02cee3a`) found exact
source-to-leaf agreement for all four primitives.

This verifies **combinatorial provenance of meshlets only**. It assumes the
trace faithfully describes its companion DAG. More importantly, a
simplifier can delete a whole closed surface while leaving a replacement's
boundary unchanged. The trace does not verify geometry, area, orientation of
the interior, overlaps or triangle correspondence. It is not a certificate
of surface coverage or animated/GPU safety.

The research fixture also audits each reduction's *oriented source-index*
boundary before and after the group replacement, refusing changed, invalid,
non-manifold or inconsistently wound boundaries. It checks only reductions
used by the given frontier. Original indices are not welded by position:
different split vertices, even if coincident in one pose, cannot be assumed
to skin identically. This condition can be overly restrictive and is still
not sufficient: a synthetic test shows deletion of a whole closed component
without any boundary change. Matching an index proves neither multi-primitive
correspondence nor numerical GPU parity. No renderer or strict-selection
policy is changed; Certified remains Source. A hypothetical `trace_only`
choice in the release probe also requires the earlier one-pose exact-edge
audit and the outward witness estimate, but is diagnostic only, not a safe
selection. Timings for fixture building now include provenance and replacement
audits, so they cannot be compared directly to previous fixture build times.

## Release fixture results

Release research job `160155639499` (run `51804671903`, commit `96bf33ea`)
passed on a shared Linux runner. The traced sphere build matched the ordinary
DAG and its selected cuts passed the combinatorial frontier test; the two
mixed sphere cuts used 12 and 14 reductions, but their selected reductions
failed the exact index-boundary audit (only 2 of 17 total groups passed).
This is not evidence of a crack: the audit intentionally does not weld split
vertices or prove the simplifier's topology.

| Fixture / primitive | reductions with exact indexed boundary | candidate frontiers | candidate cuts whose used groups all pass |
|---|---:|---:|---:|
| Mannequin p0 | 153 / 186 | 3 / 3 | 1 / 3 |
| Mannequin p1 | 14 / 125 | 3 / 3 | 0 / 3 |
| Fox p0 | 0 / 0 | 3 / 3 | 3 / 3 (no reductions) |
| Rigged Figure p0 | 0 / 1 | 3 / 3 | 2 / 3 (zero reductions) |

These are the three fixed cuts per primitive; pose changes do not change the
DAG trace. On the 16 Mannequin poses and four budgets, both primitives stayed
Source even in the *hypothetical* trace-and-edge diagnostic: p0's source
fails the position-welded edge audit, and p1's candidate cuts include
raw-degenerate edges. Fox and Rigged Figure chose source-identical cuts. The
near Mannequin p0 cut did use two index-boundary-preserving reductions, but
this alone does not prove coverage or establish skinning-safe borders. No
useful safe simplification is demonstrated yet.

## macOS performance gate

The separate Cull BVH run `51798477850` on commit `d1e57258` initially could
not acquire a macOS runner. Its next attempt ran and failed the within-run
`cpu` scene `auto/linear` gate: paired ratio 1.57 against limit 1.25, with
reported auto and linear p50s 13.172 and 9.464 ms. The ratio is a paired
statistic, not necessarily the ratio of the two displayed medians. The test
is unrelated to the *experimental* trace path, but causation is not known;
a further same-commit rerun passed. Its displayed CPU p50s were 7.431 ms
auto and 7.798 ms linear, compared with 13.172 and 9.464 ms in the failure.
This establishes that the failure did not reproduce on that repeat, not why
it happened. The limit was not changed and failure is not dismissed as noise.

## M1 fixture confirmation

The user reported one successful CPU run on a MacBook Air M1, Rust 1.97.1,
commit `ec5bfd4dd62523bba2bb479ac8000d0472046475` ([PR comment](https://github.com/kemperrrrr/ornis/pull/645#issuecomment-8071702411)).
The raw log was not independently inspected. The command was the same
`expanded_pose_study` release probe described in the conservative follow-up.
All four source-to-leaf comparisons were true; group totals and boundary
results matched the Linux release study above. All candidate frontiers passed.
The reported choices and edge/group diagnostics also matched the Linux
results; reported seam diagnostics were zero. Those observations do not
upgrade any of the diagnostics to a proof of surface or skinning safety.

The run had a concurrent `cargo xtask pre-push` with compilation and rising
system load, so its timings are **not clean M1 performance measurements** and
cannot establish a performance regression or real-time suitability. Reported
per-pose medians in milliseconds, for traceability only:

| Fixture | BVH | full outward | cheap | sampled f64 | edge | fixture build |
|---|---:|---:|---:|---:|---:|---:|
| Mannequin | 28.705 | 238.117 | 53.716 | 1906.080 | 37.951 | 256.880 |
| Fox | 1.575 | 11.644 | 2.970 | 139.593 | 3.591 | 2.898 |
| Rigged Figure | 0.385 | 3.684 | 1.251 | 47.521 | 1.090 | 2.402 |

The reported maximum CPU skinning residuals were `2.59e-7`, `1.0361e-5`, and
`2.24e-7`, respectively; these are observations, not bounds. Fixture build
now includes the provenance and replacement audits and is not directly
comparable to the earlier M1 study. The user reported `exit 0`, 1 test passed,
and test time 55.30 seconds. No clean rerun is needed to establish the observed
functional agreement, but one would be necessary for new M1 performance
claims.
