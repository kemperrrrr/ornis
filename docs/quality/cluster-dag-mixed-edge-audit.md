# Mixed-cut edge and component audit (research)

The previous uniform-level guard is conservative but rejects every mixed cut,
including cuts that may have compatible borders. This experiment examines a
narrower, exact *necessary* condition without changing the actual selector:
`edge_only` outputs are hypothetical diagnostics, never selected for the seam
report or renderer. `Certified` still always returns Source.

For one primitive at one already-computed CPU pose, the audit groups directed
edges by exact bind-position bits (signed zeros normalized). It rejects
nonfinite or invalid inputs, zero-length raw edges, more than two incidents,
same-direction pairs, or a pair whose posed endpoints differ bit-for-bit.
The cut's directed boundary and its posed endpoints must exactly match the
source primitive's. Every index-connected source component must be touched by
the cut, and each candidate triangle must use source vertices from one such
component. Vertex indices are local to the original primitive; no geometric
nearest-neighbour pairing or tolerance is used. Source and candidate must use
the same raw index domain. The check is deliberately conservative and may
reject seams that are geometrically coincident but bit-different.

This does **not** prove coverage, correct topology, absence of self-overlap,
or correct multi-primitive or GPU seams. In particular, a regression test
shows that two closed shells sharing just one vertex form one index component:
one can vanish while the audit still passes. Different surfaces can also have
coincident edges. The audit checks a single CPU pose, not all animation poses;
its bit equality does not establish equality in another skinning path.
The witness calculation is also not an end-to-end production certificate.
None of these results justifies accepting a cut in strict mode.

Tests include a simplified planar patch, a boundary split/T-junction,
different posed endpoints, loss of a disconnected closed component, and the
shared-vertex counterexample. The existing synthetic DAG sphere and the
release multi-model probe report exact audit results and hypothetical choices
alongside the unchanged uniform-level-guarded choices. The audit is timed
separately; it rebuilds its maps for each candidate and pose, so timing is
not an optimized implementation. Actual fixture measurements are pending.
