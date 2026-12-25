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
not an optimized implementation.

## Release study

Research job `160133231123`, run `51797593679`, passed on a shared Linux CI
runner. Counts below cover all three candidate cuts, all poses and both
Mannequin primitives where applicable; timing is the median of one observation
per pose for all candidate audits combined, including rebuilding source maps.
These are CPU measurements, not an M1 or GPU benchmark.

| Fixture | Source audits | Candidate audits | median audit ms |
|---|---|---|---:|
| Mannequin, 16 poses × 2 primitives | p0: 16 non-manifold; p1: 16 pass | p0: 48 non-manifold; p1: 48 degenerate raw edge | 14.382 |
| Fox, 16 poses | 16 pass | 48 pass | 1.254 |
| Rigged Figure, 5 poses | 5 pass | 15 pass | 0.538 |

The hypothetical audit-based choices matched the existing guarded choices
at all 212 fixture/pose/budget combinations: Mannequin remained Source; Fox
and Rigged Figure selected their source-identical cuts. It did not unlock a
useful reduction on these animated fixtures. The two actual mixed sphere DAG
cuts (772 and 386 vs 3072 triangles) passed the audit, but the ordinary guard
still rejected them; passing does not prove coverage or safe animated seams.

For Mannequin p0, `NonManifold` is with position-bit welding and could combine
unrelated coincident geometry: it is not a diagnosis of a defective asset.
For p1, the *candidate* has an edge whose raw endpoint positions coincide;
the source audit passed. Such an edge may open under skinning, so simply
removing or welding these triangles to make the audit pass would be unsafe.
The exact reasons and feasibility of handling these cases remain open.

## Next research step

A stronger approach needs explicit, immutable source-primitive topology and
provenance through each simplification group, rather than position welding
alone. The current builder records simplified groups' members, but the
research probe does not have a verified map from every reduction to its
produced clusters. A future verifier could check that the actual DAG walk is
a complete, non-overlapping frontier over source leaves and separately verify
every replacement's boundary correspondence. Provenance by itself does not
prove that a simplified patch preserves coverage or has no folds; the
simplifier's operations or their output must also be validated. Split vertices
need a skinning-aware identity contract across every pose and rendering path,
not equality observed at one CPU pose. If any proof, topology or arithmetic
precondition is missing, keep Source. No such verifier or runtime integration
is claimed by this experiment.
