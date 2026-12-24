# Animated DAG surface and seam probe

This is a **CPU research test**, not animated DAG support. Run
`cargo test --release -p ornis-app --test cluster_dag_skinning -- --nocapture`.
It builds the existing attribute-aware raw-geometry DAG for each starter
mannequin material. Its palettes use the engine's clip sampler, hierarchy
composition and reference skinning, with identity root and no morphs. It
samples rest and 0.37 duration of Idle, Dance and Sprint. Clips, times, root,
materials and poses are a finite fixture, not a coverage guarantee.

## Cuts and surface distance

For a common raw-coordinate perspective view, each primitive's static DAG
selects cuts at 1.5, 8 and 100 times the combined raw mesh extent. A fourth,
artificial adversarial case pairs primitive 0's near cut with primitive 1's
far cut. The log lists selected cluster levels and triangle counts, including
any mixed levels within a single cut. These are **static selection** decisions,
not a proposed animated LOD algorithm. The synthetic mixed-material case is
not a claim that production selects these two cuts together.

For each primitive and pose, the test compares the posed source and posed cut
in both directions. It deterministically selects up to 128 triangles evenly
by stored index and samples each triangle's centroid and one edge midpoint.
The logged sample count, mean and maximum are Euclidean distances to the
nearest triangle of the opposite surface, in the identity-root object units.
The test uses a CPU AABB tree to accelerate triangle distance queries and
checks it against exhaustive search on synthetic geometry. Known offsets and
self-comparison are also tested. Per-primitive search avoids hiding errors by
matching another material, but nearest-surface matching can still match an
unrelated nearby part or miss shading/visibility errors.

These are **sample maxima**, not Hausdorff distances or error bounds: samples
are not area-weighted, can miss small features or worst cases, and change when
triangle ordering changes. Floating-point calculations and degenerate triangle
fallbacks are not a certified numerical oracle. No image, silhouette, normal,
GPU or frame-time comparison is implied.

## Edge diagnostics

Edges are grouped by the exact raw endpoint positions, with signed orientation;
zero-length raw edges are ignored. The signed unmatched edges are compared
with the source boundary, both jointly and per material (`raw_delta`). A
nonzero delta signals a difference in this raw edge representation, not its
visual size. For opposite-oriented occurrences sharing exactly the same raw
edge, the test greedily pairs each forward edge with the closest still-unused
reverse edge in the current pose. It reports counts and largest endpoint gap
for within-material and cross-material pairs, plus counts exceeding `1e-4`
object units. Raw unmatched edges are also reported; open boundaries need not
be cracks. Source metrics give a baseline for inherent source-asset seams.
The synthetic seam test demonstrates a raw-welded edge opening in a pose.

This approach does not establish crack freedom. It does not pair geometrically
coincident edges with different segmentation (including T-junctions), nearly
coincident raw positions, differing winding, or edges missing from both
representations. Greedy pairing on non-manifold/multiple coincident edges can
misclassify pair identity; pairing within a primitive does not identify
individual DAG cluster ownership. Interior overlap, self-intersection,
skinning differences between samples, mixed poses, runtime LOD transitions,
blends, IK and morphs are outside the experiment. A zero measured gap or raw
delta cannot prove that a cut is watertight or visually acceptable.

## Observed CPU run

In [Quality run 51341334720, test job](https://github.com/kemperrrrr/ornis/actions/runs/51341334720/job/158613312061),
the research tests passed. The two source primitives selected 794 and 964
triangles in the far cut; their cluster levels were respectively `{2,3,4,5}`
and `{0,1,2,3,4}`. Each direction below sampled 256 points. Values are
**sampled maximum distances in object units**, source → cut / cut → source:

| Pose | Far, primitive 0 | Far, primitive 1 |
| --- | ---: | ---: |
| Rest | 0.059466 / 0.044484 | 0.054896 / 0.057025 |
| Idle 0.37 | 0.041251 / 0.029483 | 0.054646 / 0.056226 |
| Dance 0.37 | 0.040932 / 0.028287 | 0.053053 / 0.054334 |
| Sprint 0.37 | 0.055548 / 0.033800 | 0.052936 / 0.050779 |

For comparison, in Sprint at the near cut the maxima were
0.000380 / 0.000339 (primitive 0) and 0.003925 / 0.002237 (primitive 1).
For all four poses and four cut combinations, the raw boundary deltas were
zero and no paired edges exceeded the `1e-4` gap threshold. The far cut
paired 1,599 within-material and 336 cross-material edge occurrences; the
mixed-material case paired 8,880 and 336 respectively. This is a result for
this fixture and the exact edge-pairing method, **not** proof that arbitrary
seams or unseen poses are safe. Full per-scene results are emitted as CI
annotations. The overall run was not green: dependency freshness and
structural quality checks failed separately from this successful test job.

## Cluster boundaries and split-edge candidates

The extended CPU probe preserves the selected DAG cluster ID for each cut
triangle. Among exact opposite-oriented edge pairs, it additionally reports
pairs whose triangles have different cluster IDs within a primitive, their
count above `1e-4`, and the maximum posed endpoint gap. A pair across
primitives remains a material pair, even if numeric cluster IDs coincide.
The source has no DAG cluster ownership. Matching is still greedy and based on
posed endpoint distance, so coincident/non-manifold occurrences can be paired
with the wrong neighbour or hide a boundary.

A second diagnostic looks only at occurrences left unmatched by that exact
pairing. It searches opposing, approximately collinear raw edges: both
endpoints of the candidate edge must be within `1e-5` object units of the
other edge's line, and an endpoint must lie strictly inside that other edge
by more than `1e-5` object units. It interpolates the posed longer edge at the
raw projection parameter and measures its distance to the posed endpoint.
The report counts **occurrence-pair candidates**, gaps above `1e-4`, and
maximum gaps separately for different clusters within a material and for
different materials. The source's cross-material candidate count and gap are
reported as a baseline; it has no cluster baseline. An endpoint shared by two
short segments can produce two candidates; these are not independent cracks.

Both tolerances are fixed fixture-scale choices, not robust geometric predicates
or pixel thresholds. Source geometry can contain legitimate openings and
unrelated coincident lines; candidates can therefore be false positives. Exact
pairing may consume an edge before this search, and the search misses edges
with different winding, bent/non-collinear splits, near endpoints outside the
fixed tolerance, unobserved poses, intersections and partial overlaps with no
interior endpoint. It tests only selected static cuts, not transitions or a
pose-aware policy. A zero count or gap is **not** proof of watertightness;
a positive gap is a diagnostic to inspect, not a confirmed visible crack.
Synthetic tests cover a closed and an opened split, material classification,
non-collinearity and winding. The accelerated axis-sorted search can degrade
on densely overlapping coordinates and is intended only as a research probe.

### Observed extended probe

In [Quality run 51405233544, test job](https://github.com/kemperrrrr/ornis/actions/runs/51405233544/job/158835061941),
the four poses each reported 1,110 / 308 / 25 / 738 exact cross-cluster
pairs for near / middle / far / mixed-material cuts, respectively. None of
those pairs exceeded the `1e-4` posed endpoint-gap threshold. Each cut and the
source had zero unmatched raw edge occurrences, so the split-edge search had
**no eligible edges** and returned zero candidates. This is not an empirical
validation of split-edge handling on the mannequin: that behavior is exercised
by synthetic tests, not by the selected cuts. Other poses, boundaries, assets,
and T-junction types remain untested. The overall run's macOS job was cancelled
because a hosted runner could not be allocated; the cited Linux test job passed.
