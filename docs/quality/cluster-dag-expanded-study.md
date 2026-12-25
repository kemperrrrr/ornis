# Expanded CPU pose-selection study

This is a research-only extension of `cluster-dag-pose-selection.md`, **not**
production animated LOD, a certified floating-point bound, a seam-safe runtime
policy, or a GPU implementation. Run the deliberately slow probe separately:

```sh
cargo test --release -p ornis-app --test cluster_dag_skinning \
  expanded_pose_study -- --ignored --nocapture
```

The fixture set contains the existing Quaternius UAL-1 mannequin (two
primitives; Idle, Dance, Sprint), Khronos Fox (one primitive; Survey, Walk,
Run), and Khronos Rigged Figure (one primitive; one unnamed clip). It tests
rest and four fractions of each chosen clip. For the first two models it also
tests three channel-wise blends between their first two clips at 25% of each
clip duration. It uses
identity-root CPU palettes and three statically selected complete cuts, and
reports both directional witness estimates and independently sampled surface
maxima for each, plus choices at 0.5%, 1%, 2%, and 5% of bind-space extent.
The latter are experimental object-unit thresholds, not pixel error budgets.

Fox is the Khronos Group glTF Sample Assets version at commit
`6927e3f720516e33929f0361d564a2c075f4b3d2`, file
`Models/Fox/glTF-Binary/Fox.glb` (SHA-256
`d97044e701822bac5a62696459b27d7b375aada5de8574ed4362edbba94771f7`).
Model: PixelMannen, CC0; rigging and animation: tomkranis, CC BY 4.0;
glTF conversion: Asobo Studio and scurest, CC BY 4.0. Source and license:
<https://github.com/KhronosGroup/glTF-Sample-Assets/tree/6927e3f720516e33929f0361d564a2c075f4b3d2/Models/Fox>.
The upstream license and metadata are retained beside the fixture.

Rigged Figure is by Cesium, CC BY 4.0; the same Khronos source revision,
`Models/RiggedFigure/glTF-Binary/RiggedFigure.glb` (SHA-256
`d6be85417d3e256861ee733eea6916093a7af7c79c16366181fd8abcaeb38cf5`).
Source and license: <https://github.com/KhronosGroup/glTF-Sample-Assets/tree/6927e3f720516e33929f0361d564a2c075f4b3d2/Models/RiggedFigure>.
The upstream license and metadata are retained beside the fixture.

At the 1% selection and at forced far cuts, the probe reports the same
exact-edge and split-edge heuristics used in the previous study, against the
posed original surface. For the mannequin it also forces near/far choices
across the two primitives. Raw
unmatched edge counts, same-material cluster pairs and cross-material pairs
are reported separately; these are diagnostic counts, not proof of cracks or
watertightness. In particular the raw edge and junction matching assumptions,
fixed object-unit tolerances, material boundaries, nonmanifold edges and
T-junction limitations in `cluster-dag-animated-quality.md` remain in force.
These three blends are not an exhaustive transition test; mixed per-cluster
runtime choice, morph, IK, and the continuous space between sampled poses are
not covered.

Timings separately report skinning, surface/BVH construction, symmetric
witness computation, sampled validation, and seam diagnostics, in elapsed CPU
wall time; fixture/DAG construction is measured separately. They are single
unwarmed observations on the CI runner, not a benchmark, frame time, GPU time,
or evidence about an M1. Samples and seam diagnostics are research overhead
and must not be attributed to a hypothetical production selector.

## Numerical finding and fallback

The exact-arithmetic geometric argument does not certify the implementation.
A synthetic test exhibits a concrete boundary failure: the computed binary64
sqrt(3) witness is below the exact distance. An exactly equal floating-point
budget accepts it even though the exact geometric distance is larger. The test
uses an integer comparison of significands, not a rounded squared comparison.
The probe now requires an explicit experimental-or-certified assurance mode.
Certified mode always returns `Source`; the experimental mode must not be used
as a guaranteed selector. Strict fallback remains in effect until an outward-rounded implementation and all its input,
space and deformation assumptions are proven. Adding an arbitrary epsilon,
checking sampled vertices, or choosing a triangle via a float BVH does not
provide such a proof. A concrete next step is to specify and test outward
rounding for vertex displacement, including underflow, overflow, transforms,
and skinning; separately establish how the GPU's skinning arithmetic is
bounded. The witness triangle need not be the nearest for the exact argument,
but it still must be valid and the surface itself must be correctly defined.

## GPU decision

Do not integrate yet. The research computes whole deformed surfaces and makes
many nearest-triangle queries per candidate per pose; it has no proven
floating-point bound, temporal coherence, screen-space mapping, or seam-safe
mixed-cut policy. Before considering a GPU design, use the collected timings
to establish a budget, develop a conservative cheaper proxy, and test it
against exact/deformed reference surfaces across animation transitions and
more models. Any future GPU implementation needs explicit CPU/GPU arithmetic
and synchronization tests. Real M1 measurements remain a separate task.

## Initial observations (mannequin and Fox)

A release run on GitHub's Linux runner, [job 160011780924](https://github.com/kemperrrrr/ornis/actions/runs/51759666015/job/160011780924),
completed 16 poses per model (rest, twelve clip samples, three blends). At 1%,
the mannequin's first primitive chose near in all 16; its second chose near in
6 and Source in 10. At 0.5% both always chose Source; at 2% both always chose
near. At 5%, both chose middle except the first primitive at Dance@0.50, where
it chose near. These are experimental, uncertified choices.

Fox had 576 triangles in each of its three cuts, with the same multiset of
source vertex-index triples (winding disregarded); both directional witness
estimates printed as zero in every pose. Consequently every budget chose the
first cut: this fixture tests another skinned asset, **not effective reduction**
or pose-dependent LOD switching. Its source-to-cut sample sometimes reported
nonzero distances despite the zero witness: for Survey→Walk at weight 0.75,
0.001587 object units versus a printed witness of zero. The f32 sampled metric
and posed sample generation are not an exact oracle; its scale-dependent
assertion tolerance (extent × 1e-4, or about 0.0155 for Fox) permits this.
Do not use those sample maxima to certify or falsify a bound without first
addressing numerical error, degenerates, and rounding in the independent
metric. Fox's zero-error cuts also make its simplification results weak.

For these poses, selected 1% cuts and the mannequin's forced near/far material
combination had no exact-pair gaps, no raw boundary delta, and no split-edge
candidates. All source and selected unmatched counts were zero, so the
split-edge heuristic did not exercise real T-junctions. These diagnostics do
not prove the absence of cracks or characterize arbitrary mixed cluster cuts.

Across those 16 poses, median single observations in milliseconds were:

| Model | CPU skin | construct surfaces/BVHs | witness, all three cuts | sampled checks | seam diagnostics |
| --- | ---: | ---: | ---: | ---: | ---: |
| Mannequin, both primitives | 1.217 | 12.263 | 93.365 | 6.090 | 89.811 |
| Fox, one primitive | 0.244 | 0.644 | 4.524 | 1.941 | 2.875 |

These elapsed times were from one shared runner, without warmup or repetition;
they are a scope/cost signal only. The numbers do not include palette sampling
or static DAG build, and sampled checks and seam diagnostics are not part of a
hypothetical selection algorithm. They do not establish GPU performance.

## Indexed rig and numerical self-check

In [job 160022732880](https://github.com/kemperrrrr/ornis/actions/runs/51763070805/job/160022732880),
Rigged Figure had 256 original triangles; near and middle contained the same
index triples, while far contained 128. At rest its directional far witness
was 0.308563 / 0.412813 object units, versus sampled 0.058177 / 0.092210.
All four budgets selected near in rest and the four clip samples; none chose
the simplified far cut. This establishes an actual second simplified fixture,
but not successful simplification under the chosen budgets.

For Fox, the new comparison reports a maximum f32 sampled self-distance of
0.001587 even though each cut has exactly the original index triples. An
independent f64 centroid-to-own-triangle-plane calculation had maximum
residual 5.265e-15 across the 16 poses, with no sampled degenerate triangles.
The two procedures do not use identical sample sets, and the plane residual
is itself non-certified; nevertheless the exact self-distance is zero and
the f32 result is plainly not a reliable exact oracle. The self check does
not validate nearest-surface measurements between different triangles.

The same run included forced far cuts on all three models. On Rigged Figure's
far cut it found 26 exact cross-cluster pairs, no gaps above `1e-4`, no raw
boundary delta, and no unmatched edges or split-edge candidates in all five
sampled poses. The other forced and selected cuts likewise reported no gaps or
unmatched edges. These tests do not cover dynamically mixed cuts inside one
primitive, and zero unmatched edges means the split-edge search never exercised
a candidate in these assets. The synthetic split-edge tests remain the only
positive T-junction exercise, not a guarantee for production.
