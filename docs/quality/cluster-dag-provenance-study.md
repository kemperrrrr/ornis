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

This verifies **combinatorial provenance of meshlets only**. It assumes the
trace faithfully describes its companion DAG and does not validate that the
meshlet builder kept every original source triangle. More importantly, a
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

The release run on real fixtures and the investigation of the macOS CI
performance gate are pending.
