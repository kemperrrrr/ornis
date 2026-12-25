# DAG pose follow-up: bounded witness and mixed cuts

Research code in `cluster_dag_skinning` only; no renderer or GPU path was
changed. Strict (`Certified`) selection still returns the original Source.

## Rounding scope

The full symmetric experiment now uses `outward::directed`: for every input
triangle, the f32 BVH supplies an actual target triangle, then all three
source vertices choose the nearest of that triangle's three vertices using
upward-rounded f64 distance bounds. The maximum of these values covers that
triangle in exact barycentric geometry; the reverse direction is evaluated
separately. BVH optimality is unnecessary: an arbitrary real target triangle
is enough, and an invalid query rejects the result. For f32 endpoints the
conversion to f64 is exact, and even the square of the smallest nonzero
f32 separation is normal in f64. The arithmetic argument assumes IEEE
round-to-nearest with correctly rounded sqrt, no reassociation or flush to
zero, and finite valid indexed triangles. Each nonnegative operation is moved
one f64 successor upwards; min of valid upper bounds and max preserve the
inequality. Tests include the sqrt(3) boundary, subnormal f32 coordinates,
very large values, invalid input and a translated triangle. This is still
conditional reasoning, not an independently audited or production-certified
implementation; it does not prove the chosen cut's topology, or that CPU
and GPU produce the same vertices. Strict mode remains Source.

Skinning is separate: the release study reports the largest distance between
the existing f32 CPU output and a separately evaluated f64 blend using the
same *already rounded* canonical weights and palette. This is an empirical
residual only, not a bound on ideal weights, matrix composition, GPU FMA,
shader precision or a different execution order. A complete error allowance
would need bounds for normalization, palette construction and each f32 blend
operation (including overflow, subnormals and contraction), applied on both
surfaces before budget comparison. A tolerance or the observed residual
cannot supply that certificate.

## DAG mixed cut

The experiment constructs a real cube-sphere DAG and selects cuts with the
same view series used by the DAG's existing tests. It inspects mixed-level
cuts inside one primitive under a nonlinear posed deformation, reports seam
and split-edge diagnostics, and checks that the research selector refuses
them even with zero estimated error. The guard also applies to actual fixture
cuts in the experimental selector. A uniform-level cut is merely eligible
for an experimental decision, **not** proved watertight or coverage-complete;
seam diagnostics are not topology certificates. Synthetic T-junction tests
remain in place. Strict selection falls back regardless of the level.

## Cheaper witness

The proxy finds bit-identical target triangles by hash and otherwise uses a
deterministic target triangle by ordinal, without a BVH query, and the same outward vertex witnesses in both directions.
It is conditionally conservative for the same already-posed surfaces, because
any actual target triangle is a valid witness; it can be extremely loose and
reject useful cuts. The study reports both directions, timing, the full
outward result and the sampled f64 reference. The f64 comparison can find
errors but cannot certify a bound: its samples miss most of a surface. Times
are single shared-CI CPU observations, excluding the BVH build from both
witness calculations. They do not represent M1 or GPU performance.

Fixture and CI results for this revision are pending.
