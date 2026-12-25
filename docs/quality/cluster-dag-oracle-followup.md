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
Release probe, GitHub Actions shared Linux runner, run 51767436548 (research
job passed): medians of one timing per pose, milliseconds. Mannequin uses
two primitives (16 poses); Fox has one (16); Rigged Figure has one (5).

| Model | f32 sample | f64 brute-force | BVH build | max absolute f32–f64 difference |
|---|---:|---:|---:|---:|
| Mannequin | 5.008 | 473.685 | 8.808 | 0.000000563 |
| Fox | 1.781 | 30.462 | 0.515 | 0.001587 |
| Rigged Figure | 1.387 | 12.355 | 0.155 | 0.000003 |

Differences are from the displayed rounded directional maxima for all cuts
and poses, in object units, not pointwise errors. The f32 self-distance for
Fox reached 0.001587; the f64 self results all printed as 0.000000000
(less than half the last printed unit), not necessarily mathematically zero.
Fox cuts are index-identical, so these values do not demonstrate simplification
quality. The proxy is materially cheaper on these fixtures but its errors,
sampling gaps and rounding make it unsuitable as a conservative bound. This
run is not a repeated benchmark or evidence about GPU/M1 performance.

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
