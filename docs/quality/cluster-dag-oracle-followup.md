# Pose selection: numerical and seam follow-up (research, in progress)

This is not a runtime feature. `Assurance::Certified` still chooses Source.

## Independent sampled comparison

The research probe now reports `oracle64`: brute-force binary64
point-to-triangle distances, using a projection-and-edge formulation rather
than the existing binary32 BVH and barycentric routine. The same deterministic
face indices and two nominal samples per face are used; sample coordinates
are computed separately in each precision. Both directions are measured.
The oracle has its own numerical errors and checks only up to 128 faces; it
is not a Hausdorff oracle or a proof. Degenerate faces use segment/point
fallback. Tests cover scaling, large translations, thin triangles, analytic
cases, and a deliberately missed face. Surface overlap and sample density
still limit interpretation.

The existing f32 sampled BVH is the cheaper proxy studied against that
reference. `sample_ms` includes self plus both directions for each cut;
`oracle_ms` covers the same calls, excluding the shared BVH construction.
Times are aggregate single observations and are not GPU or M1 measurements.
Differences include arithmetic, search, and separately rounded sample points.
The extended fixture run has not yet been completed for this revision; no
accuracy or speed conclusion can yet be drawn.

## Outward witness arithmetic

A small experimental helper advances each nonnegative distance arithmetic
result one binary64 successor. For finite f32 endpoints, conversion is exact,
and their smallest nonzero separation and its square stay normal in f64.
Subject to IEEE round-to-nearest, gradual underflow, correctly rounded sqrt,
and no reassociation, this bounds distance between the *already rounded CPU
vertices*. The sqrt(3) counterexample and finite extremes are regression
tests. This is not an end-to-end certificate: the helper is not connected to
the full traversal/selection, compiler and platform assumptions are not
independently established, topology/coverage remain unverified, and no error
bound covers skinning, GPU arithmetic, morphing, or the ideal pose. A strict
consumer must still choose Source. Even if posed-vertex distances were proved,
skinning error would need a separate bound accounting for weights, matrices,
operations, and CPU/GPU differences; an unspecified epsilon is not sufficient.

## Mixed cuts within a primitive

A synthetic single-primitive mesh has one coarse edge meeting two fine edges,
with distinct owners and a midpoint that can move out of the edge in the
posed mesh. Both a visually closed and an opened T-junction are rejected by a
research-only uniform-level guard; the existing junction diagnostic detects
the example but its tolerances cannot certify arbitrary topology. The guard
is not wired into a DAG traversal or runtime. Uniform level alone does not
prove compatible borders or original coverage. Until valid topology and seam
certificates exist, the strict selector falls back to Source, including for
mixed cuts.
