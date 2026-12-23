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
