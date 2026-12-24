# Cluster DAG: skinning research (CPU only)

This experiment does **not** enable an animated DAG. Run with
`cargo test --release -p ornis-app --test cluster_dag_skinning -- --nocapture`.
It builds the existing raw-geometry DAG independently for each starter
mannequin material primitive. It samples the authored rest pose and times
0, 0.37 and 0.73 of Idle, Dance and Sprint, using the engine's clip track
samplers, skeleton composition and reference skin blend. Poses are not a
coverage proof. Morph targets are explicitly rejected; layer blending,
object animation, IK, and other possible transforms are not sampled.
The experiment uses an identity skeleton root and reports in that frame.

## What is checked

* Every cluster vertex references an existing original vertex. Thus a
  renderer fetching the original joint and weight lanes for that index would
  retain those lanes; the test does **not** implement such a renderer. The
  coarsest level must have dropped at least one finest-level index, so this
  does not imply that the deformation of removed geometry was preserved.
* For each cluster, build bind-space AABBs of the vertices with positive
  influence per joint. At a sampled pose transform the eight corners of
  each nonempty box by that joint's final palette matrix, and union them.
  The reference-skinned triangle corners must fall inside with a `1e-4`
  tolerance. Refit the DAG BVH bottom-up from those bounds and check each
  parent contains its direct children. Diagnostic counts compare posed
  corners against the original static meshlet spheres; corners are counted
  per triangle, so shared vertices can count more than once.
* Compare all pairs of exactly coincident raw positions across the two
  primitives after skinning. This is a diagnostic, not a boundary-edge,
  topology or mixed-LOD seam proof. A separate synthetic example shows that
  equal positions influenced by different joints can separate, and that
  negative weights defeat a convex bound.

## Why the bound is a candidate, not production-ready

With finite affine palette matrices, nonnegative weights normalized to sum
one, and no morphs, every per-joint transformed vertex lies inside its
transformed joint box. The skinned vertex is their convex combination, so
it lies in the AABB union in **exact arithmetic**. Triangle interiors are
convex combinations of the skinned corners. Refitting a tree from these
cluster bounds encloses its drawn geometry. The test deliberately rejects
negative, nonfinite and near-zero-sum inputs and out-of-range *positive*
influences, although the runtime has fallbacks and can accept negative
lanes. A production design must account for every runtime input and GPU
semantics or fall back safely. `1e-4` is a test tolerance, **not** a proven
outward-rounding margin for CPU/GPU floating point; overflow, numerical
error, matrix spaces, per-instance transforms and synchronization need
explicit treatment. The method can be very loose and its memory and per-frame
cost have not been measured.

Bounding the drawn triangles alone does not make the current static LOD
errors or BVH LOD spheres valid under deformation, preserve shared group
selection, repair cracks, or validate backface cones, occlusion/Hi-Z and
morph targets. Correctness requires pose-aware conservative error/selection
and seam handling (or a safe fallback), as well as renderer/GPU validation.

## Observed CI result

On Linux in [Quality run 51325828346](https://github.com/kemperrrrr/ornis/actions/runs/51325828346),
the two research tests passed for both primitives at all ten sampled poses.
The joint-box and BVH checks use the tolerance described above. For example,
primitive 0 had 325 clusters and 3,305 finest-level vertex indices absent
from its coarsest level. Its static raw-geometry meshlet spheres missed the
following numbers of **triangle-corner occurrences** after skinning:

| Pose | Static-sphere misses |
| --- | ---: |
| Rest | 0 |
| Idle, 0.37 duration | 24,456 |
| Dance, 0.37 duration | 21,996 |
| Sprint, 0.37 duration | 28,332 |

These are not counts of invisible triangles or culling failures: they show
that the old spheres cannot be assumed to enclose sampled skinned geometry.
The test emits the other pose and cross-primitive diagnostics in its run log;
GitHub annotations expose only a subset. Neither the successful samples nor
these counts establish a bound for untested poses or animated LOD quality.
