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

## Results and reproducibility

GitHub Actions release research job `160057372967` (run 51773812669)
passed on a shared Linux runner. Medians below are one observation per pose,
including both directions and all three cuts. Mannequin has two primitives
(16 poses), Fox one (16), Rigged Figure one (5). `cheap` includes building
its exact-face hash each time. Surface construction / BVH build is separate.

| Model | BVH build ms | full outward ms | cheap ms | f64 samples ms | max skin residual |
|---|---:|---:|---:|---:|---:|
| Mannequin | 8.787 | 84.896 | 20.555 | 540.011 | 0.000000256 |
| Fox | 0.500 | 3.924 | 0.946 | 34.848 | 0.000010361 |
| Rigged Figure | 0.156 | 1.243 | 0.395 | 14.436 | 0.000000225 |

The cheap proxy was roughly 3–4 times faster than the full outward walk in
these observations. On the 212 fixture/pose/budget decisions (0.5–5% of
extent), reconstructing decisions from the rounded reported bounds gave the
same cut as the full walk. This is not a general accuracy claim: Fox's cuts
are index-identical, Rigged Figure's near cuts are identical, and the
synthetic `cheap_witness_can_be_safe_but_too_loose` test demonstrates a case
where an arbitrary fallback is much looser than a BVH witness. The f64 sampled
maxima did not exceed either bound beyond the probe's explicit tolerance;
this is an empirical spot check, not proof. The skin residual is object units,
and reflects only the computation described above.

The actual sphere DAG selected mixed levels `{1,2}` at distance 24 and
`{1,3}` at 48: 772 and 386 triangles versus 3072 source triangles. The
heuristics reported zero unmatched edges, cluster gaps, and split candidates
in both poses; the selector still refused both. The test's smooth synthetic
deformation is not a skinned fixture and zero diagnostics do not establish
coverage or watertightness. The separate synthetic T-junction demonstrates
that split edges can open.

To reproduce the probe on the user's M1, from the repository root, with its
required Rust toolchain and native dependencies installed:

```sh
cargo test --locked --release -p ornis-app --test cluster_dag_skinning \
  expanded_pose_study -- --ignored --nocapture 2>&1 | tee pose-study-m1.log
```

The first run includes build costs in wall time (not in the reported inner
phases). Repeat on a stable, idle machine and retain individual logs; the
reported measurements are CPU-only, not GPU timings. Fixture paths and sample
poses are built into the test. Do not infer real-time or screen-space quality
from these timings or samples.

## Apple M1 CPU measurement

The user reported three successful runs on a MacBook Air with Apple M1,
Rust 1.97.1 and commit `4dc7b32e21e973ab6aefae1b25583f751f551a06` in
[PR #645](https://github.com/kemperrrrr/ornis/pull/645#issuecomment-8065230506).
These are the user's summarized results; raw logs were not independently
inspected here. `caffeinate -i` was used, no other cargo/rustc processes
were running, but GUI applications and VPN remained active. The machine was
not fully idle; load averages and the full conditions are in the comment.
This is a CPU experiment, not GPU or screen-space performance.

The first run included a 3m43s release build (240s wall, 13.43s test).
The second and third were already built (14s wall each, 13.39s and 13.36s
in the test). Per-pose medians below are from the second run and cover both
directions and all three cuts. The other two runs had similar medians; these
are not confidence intervals or a controlled benchmark.

| Model | BVH build ms | full outward ms | cheap ms | f64 samples ms | max skin residual |
|---|---:|---:|---:|---:|---:|
| Mannequin, 2 primitives, 16 poses | 8.622 | 65.434 | 14.262 | 446.709 | 0.000000259 |
| Fox, 16 poses | 0.500 | 3.289 | 0.841 | 30.367 | 0.000010361 |
| Rigged Figure, 5 poses | 0.149 | 1.021 | 0.343 | 12.237 | 0.000000224 |

The cheap walk was roughly 4.6×, 3.9× and 3.0× faster respectively than
the full outward walk, excluding the shared surface/BVH build. These timings
compare research computations, not frame time. The skin residual is an
observed difference under the limited f64 comparison described above, **not**
a certified CPU/GPU error allowance.

All three runs reported the same selections. The conservative mixed-level
guard rejected every Mannequin candidate, so all budgets selected Source;
Fox selected a 576-triangle cut identical to the source; Rigged Figure
selected a 256-triangle source-identical cut, not its simplified 128-triangle
far cut. Thus agreement between full and cheap decisions on these fixtures
does **not** demonstrate effective simplification. Reported unmatched edges,
boundary deltas and gap diagnostics were zero, including forced far and mixed
cuts, but those diagnostics neither prove coverage nor certify seams. The
user's forced mixed choices were across Mannequin primitives; the synthetic
sphere test above separately exercises a mixed-level cut inside one primitive.
