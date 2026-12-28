//! Posed bounds of a cluster DAG's clusters and hierarchy (#385): with
//! one palette of joint matrices (one pose), spheres bounding the posed
//! geometry of every cluster and BVH node.
//!
//! The bound of a cluster is built per joint: the axis-aligned box of
//! the bind positions of its vertices the joint influences (a positive
//! weight), transformed by the joint's matrix (its eight corners), and
//! unioned over the joints into one box. A posed vertex is a convex
//! combination of its joints' transforms of its bind position, each in
//! that joint's box, and posed triangle interiors are convex
//! combinations of posed corners: the one box, being convex, holds them
//! all, and the returned sphere is the box's circumsphere, grown by
//! `PAD` for the rounding of the corner transforms. The argument is
//! exact arithmetic; the pad is an empirical margin over that rounding,
//! in the spirit of `docs/quality/cluster-dag-skinning.md`, not a
//! floating-point proof.
//!
//! The convex combination is the normalized blending skinning runtimes
//! apply (weights summing to one, as glTF requires); the lanes carry no
//! such promise ([`DagSkin::valid`](super::DagSkin) checks only
//! finiteness, sign and a positive sum), so normalizing is the caller's
//! side of the contract.
//!
//! The posed LOD errors are refit in [`errors`] (the same
//! largest-distance quantity in posed space) and the hierarchy's
//! posed LOD spheres here, so LOD selection follows the pose; this
//! module refits the bounds.

use std::collections::BTreeMap;

pub(super) mod errors;

use super::reduce::merge;
use super::{BvhChildren, ClusterDag, ClusterLod, DagSkin, LodSphere};

/// Growth of a posed sphere's radius per unit of its radius and the
/// magnitudes of its centre (`2^-12`): above the rounding of the corner
/// transforms and the sphere merges that produced the sphere, which
/// scales with both (the hierarchy build pads its spheres the same
/// way, in `bvh/build.rs`, with a smaller factor for merges alone).
const PAD: f32 = 1.0 / 4096.0;

/// Smallest per-vertex weight sum the runtime skinning normalizes by:
/// `canonical_staged_weights` (in ornis-animation) falls back to joint
/// 0 at or below `1e-6`, so at or below it (or at a non-finite sum) the
/// refit fails closed rather than bound a pose it did not model.
const MIN_WEIGHT_SUM: f32 = 1.0e-6;

/// One vertex's weight sum, kept when the runtime skinning normalizes
/// by it: finite and above [`MIN_WEIGHT_SUM`].
fn usable_sum<const LANES: usize>(weights: &[f32; LANES]) -> Option<f32> {
    let sum: f32 = weights.iter().sum();
    (sum.is_finite() && sum > MIN_WEIGHT_SUM).then_some(sum)
}

/// One joint's pose matrix, column-major like the skinning palette:
/// skinning a point `p` by it is
/// `m[0] * p.x + m[1] * p.y + m[2] * p.z + m[3]`, lane-wise over `xyz`
/// (the last column carries the translation). The fourth row is
/// ignored: the matrix is affine, as `glam::Mat4::transform_point3`
/// expects (no perspective divide).
pub type JointMatrix = [[f32; 4]; 4];

/// A sphere in object space bounding posed geometry: a bound, with no
/// simplification error (it is not an [`LodSphere`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PosedSphere {
    /// Centre of the sphere.
    pub center: [f32; 3],
    /// Radius of the sphere.
    pub radius: f32,
}

/// An axis-aligned box, grown point by point.
struct Bounds {
    /// Smallest corner.
    min: [f32; 3],
    /// Largest corner.
    max: [f32; 3],
}

impl Bounds {
    /// The box holding only `point`.
    fn new(point: [f32; 3]) -> Self {
        Self {
            min: point,
            max: point,
        }
    }

    /// Grows the box to hold `point`.
    fn include(&mut self, point: [f32; 3]) {
        for ((min, max), value) in self.min.iter_mut().zip(&mut self.max).zip(&point) {
            *min = min.min(*value);
            *max = max.max(*value);
        }
    }

    /// The eight corners of the box.
    fn corners(&self) -> [[f32; 3]; 8] {
        std::array::from_fn(|corner| {
            std::array::from_fn(|lane| {
                if corner & (1 << lane) != 0 {
                    self.max[lane]
                } else {
                    self.min[lane]
                }
            })
        })
    }
}

/// `point` transformed by `matrix` (see [`JointMatrix`]).
fn transform(matrix: &JointMatrix, point: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|lane| {
        matrix[0][lane] * point[0]
            + matrix[1][lane] * point[1]
            + matrix[2][lane] * point[2]
            + matrix[3][lane]
    })
}

/// Half the extent of `bounds` along `lane`, squared.
fn half_sq(bounds: &Bounds, lane: usize) -> f32 {
    let half = (bounds.max[lane] - bounds.min[lane]) / 2.0;
    half * half
}

/// Whether every lane of `matrix` is finite.
fn finite(matrix: &JointMatrix) -> bool {
    matrix.iter().flatten().copied().all(f32::is_finite)
}

/// Whether `sphere` can bound: its centre and radius are finite (an
/// overflowed sphere would contain nothing — the dangerous direction
/// for a bound).
fn usable(sphere: &PosedSphere) -> bool {
    sphere.radius.is_finite() && sphere.center.iter().copied().all(f32::is_finite)
}

/// `sphere` grown by [`PAD`] of `radius + Σ|centre|` (and an ulp), the
/// shape of the hierarchy build's padding in `bvh/build.rs` with this
/// module's factor: the rounding of the transforms and merges behind a
/// far-from-origin small sphere is set by its centre's magnitude, not
/// its radius.
fn padded(sphere: PosedSphere) -> PosedSphere {
    let magnitude = sphere.radius + sphere.center.iter().map(|lane| lane.abs()).sum::<f32>();
    PosedSphere {
        radius: sphere.radius + PAD * magnitude + f32::EPSILON,
        ..sphere
    }
}

/// The posed sphere of one cluster: the union of its joints' bind boxes
/// under `palette`, as a sphere (see the module docs); [`None`] when a
/// referenced joint has no finite matrix in `palette`.
fn cluster_sphere(
    vertices: &[u32],
    positions: &[[f32; 3]],
    skin: &DagSkin<'_>,
    palette: &[JointMatrix],
) -> Option<PosedSphere> {
    let mut boxes: BTreeMap<u16, Bounds> = BTreeMap::new();
    for &vertex in vertices {
        let at = vertex as usize;
        let position = *positions.get(at)?;
        for (&weight, &joint) in skin.weights[at].iter().zip(&skin.joints[at]) {
            if weight > 0.0 {
                if joint as usize >= palette.len() {
                    return None;
                }
                boxes
                    .entry(joint)
                    .or_insert_with(|| Bounds::new(position))
                    .include(position);
            }
        }
    }
    let mut posed: Option<Bounds> = None;
    for (joint, bind) in &boxes {
        let matrix = &palette[*joint as usize];
        if !finite(matrix) {
            return None;
        }
        for corner in bind.corners() {
            let point = transform(matrix, corner);
            if !point.iter().copied().all(f32::is_finite) {
                return None;
            }
            match &mut posed {
                None => posed = Some(Bounds::new(point)),
                Some(bounds) => bounds.include(point),
            }
        }
    }
    let bounds = posed?;
    let center =
        std::array::from_fn(|lane| bounds.min[lane] + (bounds.max[lane] - bounds.min[lane]) / 2.0);
    let radius = (half_sq(&bounds, 0) + half_sq(&bounds, 1) + half_sq(&bounds, 2)).sqrt();
    let sphere = padded(PosedSphere { center, radius });
    usable(&sphere).then_some(sphere)
}

/// The sphere enclosing `spheres` (the default for none, which a built
/// hierarchy never holds).
fn enclose(spheres: impl Iterator<Item = PosedSphere>) -> PosedSphere {
    let merged = merge(spheres.map(|sphere| LodSphere {
        center: sphere.center,
        radius: sphere.radius,
        error: 0.0,
    }));
    padded(PosedSphere {
        center: merged.center,
        radius: merged.radius,
    })
}

impl ClusterDag {
    /// The posed bounding sphere of every cluster, in cluster order:
    /// with the skinning lanes `skin` over `positions` (the build's) and
    /// the pose `palette` (one [`JointMatrix`] per joint index), a
    /// sphere bounding the cluster's posed triangles (see the module
    /// docs); the spheres carry no error.
    ///
    /// [`None`] when the inputs fail closed: a lane count other than
    /// `positions`' (see [`DagSkin`]), a non-finite position, a
    /// referenced joint past `palette` or with a non-finite matrix
    /// lane, a vertex weight sum at or below the runtime normalization
    /// threshold, or a sphere overflowing to non-finite bounds.
    #[must_use]
    pub fn posed_spheres(
        &self,
        positions: &[[f32; 3]],
        skin: &DagSkin<'_>,
        palette: &[JointMatrix],
    ) -> Option<Vec<PosedSphere>> {
        let finite_positions = positions
            .iter()
            .all(|position| position.iter().all(|lane| lane.is_finite()));
        let sums_ok = skin
            .weights
            .iter()
            .all(|weights| usable_sum(weights).is_some());
        if !skin.valid(positions.len()) || !finite_positions || !sums_ok {
            return None;
        }
        let set = &self.clusters;
        set.meshlets
            .iter()
            .map(|meshlet| cluster_sphere(set.meshlet_vertices(meshlet), positions, skin, palette))
            .collect()
    }

    /// The posed bounding sphere of every BVH node, in node order, from
    /// the clusters' posed spheres `clusters` (one per cluster, as
    /// [`Self::posed_spheres`] returns them): the refit of the nodes'
    /// bounds (centre and radius), bottom-up, reusing the caller's
    /// cluster spheres. The nodes' LOD spheres are untouched: walk
    /// skipping stays bind-pose (see the module docs).
    ///
    /// [`None`] when `clusters` is not one sphere per cluster, or any
    /// sphere in it or merged from it is non-finite.
    #[must_use]
    pub fn posed_bvh_spheres_from(&self, clusters: &[PosedSphere]) -> Option<Vec<PosedSphere>> {
        if clusters.len() != self.clusters.meshlets.len() || !clusters.iter().all(usable) {
            return None;
        }
        // Breadth-first storage: children follow their parent, so the
        // reverse pass refits every node after its children.
        let mut spheres = vec![PosedSphere::default(); self.bvh.nodes.len()];
        for (index, node) in self.bvh.nodes.iter().enumerate().rev() {
            spheres[index] = match &node.children {
                BvhChildren::Clusters(range) => enclose(
                    self.bvh.clusters[range.start as usize..range.end as usize]
                        .iter()
                        .map(|&cluster| clusters[cluster as usize]),
                ),
                BvhChildren::Nodes(range) => {
                    enclose((range.start..range.end).map(|child| spheres[child as usize]))
                }
            };
        }
        if spheres.iter().all(usable) {
            Some(spheres)
        } else {
            None
        }
    }

    /// The posed bounding sphere of every BVH node, in node order: the
    /// refit of the nodes' bounds (centre and radius) from their
    /// clusters' posed spheres, bottom-up. The nodes' LOD
    /// spheres are untouched: walk skipping stays bind-pose (see the
    /// module docs). [`None`] when [`Self::posed_spheres`] is, or when
    /// a merged node sphere overflows to non-finite bounds.
    // qual:api — public refit; the posed GPU records of #385 build on `posed_bvh_spheres_from`.
    #[must_use]
    pub fn posed_bvh_spheres(
        &self,
        positions: &[[f32; 3]],
        skin: &DagSkin<'_>,
        palette: &[JointMatrix],
    ) -> Option<Vec<PosedSphere>> {
        let clusters = self.posed_spheres(positions, skin, palette)?;
        self.posed_bvh_spheres_from(&clusters)
    }
}

/// The posed LOD sphere of every BVH node, in node order, from the
/// clusters' posed bounds `posed`: the merge of the subtree's posed
/// parent spheres, bottom-up, mirroring the build (see
/// `BvhNode::lod`), padded like the posed bounds.
pub(crate) fn posed_node_lods(dag: &ClusterDag, posed: &[ClusterLod]) -> Vec<LodSphere> {
    let mut lods = vec![LodSphere::default(); dag.bvh.nodes.len()];
    for (index, node) in dag.bvh.nodes.iter().enumerate().rev() {
        let merged = match &node.children {
            BvhChildren::Clusters(range) => merge(
                dag.bvh.clusters[range.start as usize..range.end as usize]
                    .iter()
                    .map(|&cluster| posed[cluster as usize].parent),
            ),
            BvhChildren::Nodes(range) => {
                merge((range.start..range.end).map(|child| lods[child as usize]))
            }
        };
        let grown = padded(PosedSphere {
            center: merged.center,
            radius: merged.radius,
        });
        lods[index] = LodSphere {
            center: grown.center,
            radius: grown.radius,
            error: merged.error,
        };
    }
    lods
}
