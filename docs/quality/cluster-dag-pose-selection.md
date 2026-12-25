# Pose-dependent cut selection: CPU witness experiment

This is a **research-only CPU probe**, not a renderer feature or a certified
selection algorithm. Run `cargo test --release -p ornis-app --test
cluster_dag_skinning -- --nocapture`. It evaluates three complete DAG cuts
selected *statically* for near, middle and far views, for each mannequin
primitive and each of rest, Idle, Dance and Sprint at 0.37 clip duration.
Their pose-dependent error is evaluated **after** CPU skinning, and the
prototype chooses the candidate with fewest triangles whose error estimate
fits an object-space budget. Budgets are 0.5%, 1%, 2%, and 5% of the combined raw
mesh extent. These values are experimental, not screen-space pixel errors.
Cuts are chosen independently per material; this is not shared group traversal,
not a runtime mixed-LOD policy and not a guarantee of crack-free boundaries.

## Witness construction

For each posed source triangle, a BVH query at its centroid chooses one
triangle of the posed target. Each source vertex takes the closest **vertex**
of that one target triangle as its witness. Interpolating the three witnesses
using the source point's barycentric weights stays inside that target triangle.
In exact arithmetic, the norm of the interpolated displacement is at most the
largest of the three vertex displacements. The maximum over all source
triangles is therefore a directed distance upper bound for the complete
piecewise-linear surfaces. Run the construction in both directions and take
the larger result. The BVH need not find the *optimal* witness triangle for
this argument, although a poor witness can make the estimate much looser.
The prototype also reports the previous independently sampled directed
nearest-surface distances; these sample maxima are lower bounds only for the
particular sampled points, not independent exhaustive validation.

The proof assumes exact arithmetic. The implementation uses f32 for BVH
search and f64 for witness distances and is **not outward rounded**. Its
numbers must not be treated as certified upper bounds in floating point.
A nonempty, indexed, finite surface in a limited coordinate range, finite joint
matrices, nonnegative nonzero influences, valid positive joint indices and no
morphs are required in this experiment. Invalid/unsupported input, a failed
witness query, an invalid budget or no passing candidate yields `Source`: the
original posed mesh, **not** an unverified finest DAG cut. The fixture is
validated and built specifically for this experiment; this is not a complete
runtime fallback implementation.

## Limits and validation

The calculation is per pose and directly evaluates both whole posed surfaces;
it is far too expensive as a proposed per-frame algorithm and includes work a
renderer would normally avoid. It does not establish conservative bounds over
future poses, GPU skinning, floating-point overflow or roundoff, arbitrary
instance transforms, projection, LOD transitions, visibility, normals,
materials or topology. It cannot establish watertightness: a small geometric
surface distance can coexist with a crack, and independent primitive choices
can introduce one. The test does not implement IK, morphs or a dynamic DAG
refit. Source fallback is the research policy when the numeric estimate does
not qualify; production use would need a proven numerical margin, support or
fallback for all input cases, a seam-safe selection rule and GPU verification.

Synthetic tests check interior witness interpolation, a known displacement,
both directions, asymmetric surfaces, candidate ranking, and invalid-input
fallback. The full fixture test checks sample maxima against witness estimates
with `1e-4` tolerance. These checks are not a formal floating-point proof.

## Observed CPU run

[Linux test job 159223304586](https://github.com/kemperrrrr/ornis/actions/runs/51520616761/job/159223304586)
passed for both primitives and four poses. Combined raw extent was 1.944454
object units. With budgets 0.009722 / 0.038889 / 0.097223 (0.5% / 2% /
5%), both primitives chose Source / near / middle respectively in all four
poses. At the far cut, the witness estimates were much larger than the
sampled surface distances; for Sprint, source→cut / cut→source were
0.195442 / 0.258048 for primitive 0 and 0.103862 / 0.119372 for primitive 1,
versus sampled maxima of 0.055548 / 0.033800 and 0.052936 / 0.050779.
These comparisons do not measure the true maximum or prove the f64 estimate
is rounded upward. The initial overall run was red due to a separate Clippy
lint; the lint was subsequently fixed.

In the [next test job 159231092711](https://github.com/kemperrrrr/ornis/actions/runs/51523006136/job/159231092711),
the probe emitted results for the added 1% budget (0.019445 object units):
primitive 0 chose near in all four poses; primitive 1 chose near at rest and
Idle but Source at Dance and Sprint. This demonstrates a pose-dependent
choice on this fixture, not its visual correctness or a certified bound.
That job failed separately when the `ornis-llvm2gpu` e2e process received
SIGSEGV; the pose probe's results were emitted before the failure. A retry was
cancelled after the job's 25-minute timeout. Neither failure establishes a
cause or invalidates the need for a complete passing test run.
