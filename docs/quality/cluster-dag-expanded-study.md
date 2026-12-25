# Expanded CPU pose-selection study

This is a research-only extension of `cluster-dag-pose-selection.md`, **not**
production animated LOD, a certified floating-point bound, a seam-safe runtime
policy, or a GPU implementation. Run the deliberately slow probe separately:

```sh
cargo test --release -p ornis-app --test cluster_dag_skinning \
  expanded_pose_study -- --ignored --nocapture
```

The fixture set contains the existing Quaternius UAL-1 mannequin (two
primitives; Idle, Dance, Sprint) and Khronos Fox (one primitive; Survey, Walk,
Run). For each, it tests rest, four fractions of each chosen clip, and three channel-wise blends
between the first two clips sampled at 25% of their durations. It uses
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

At the 1% selection, the probe reports the same exact-edge and split-edge
heuristics used in the previous study, against the posed original surface. For
the mannequin it also forces near/far choices across the two primitives. Raw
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
The probe's `choose` remains exploratory; it must not be used as a guaranteed
selector. A strict consumer has to choose `Source` whenever it requires a
certified bound, until an outward-rounded implementation and all its input,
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
