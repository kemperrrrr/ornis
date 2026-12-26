//! What a DAG is built from besides positions and indices: the vertex
//! attributes the simplification keeps, and the knobs of the build.

use ornis_meshopt::vertex::Vertex;

use super::Point;

/// Clusters one group holds at most.
const GROUP_SIZE: usize = 8;

/// Rounds of simplification at most, level 0 included.
const MAX_DAG_LEVELS: usize = 32;

/// Share of its triangles a group must simplify below; a group above it
/// keeps its clusters for the next round.
const STUCK_RATIO: f32 = 0.85;

/// Weight of each normal component against position (meshoptimizer's
/// usual starting point for unit normals).
const NORMAL_WEIGHT: f32 = 0.5;

/// Weight of each texture coordinate against position.
const UV_WEIGHT: f32 = 1.0;

/// Weight of each skinning weight against position.
const SKIN_WEIGHT: f32 = 1.0;

/// Components of a normal.
const NORMAL: usize = 3;

/// Components of texture coordinates.
const UV: usize = 2;

/// Skinning influences per vertex (the engine's skinning lanes).
pub(super) const SKIN_LANES: usize = 4;

/// Attribute values per vertex the simplification sees: the normal, the
/// texture coordinates, then the skinning weights.
pub(super) const ATTRIBUTES: usize = NORMAL + UV + SKIN_LANES;

/// The knobs of a build; [`DagOptions::DEFAULT`] is what the public
/// builders use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DagOptions {
    /// Clusters one group holds at most.
    pub(crate) group_size: usize,
    /// Rounds of simplification at most, level 0 included.
    pub(crate) max_levels: usize,
    /// Share of its triangles a group must simplify below; a group above
    /// it keeps its clusters for the next round.
    pub(crate) stuck_ratio: f32,
    /// Whether the mesh's own open boundary stays in place on every level
    /// (see the module docs).
    pub(crate) lock_open_boundary: bool,
    /// Weight of each normal component against position.
    pub(crate) normal_weight: f32,
    /// Weight of each texture coordinate against position.
    pub(crate) uv_weight: f32,
    /// Weight of each skinning weight against position.
    pub(crate) skin_weight: f32,
}

impl DagOptions {
    /// The options of the public builders.
    pub(crate) const DEFAULT: Self = Self {
        group_size: GROUP_SIZE,
        max_levels: MAX_DAG_LEVELS,
        stuck_ratio: STUCK_RATIO,
        lock_open_boundary: true,
        normal_weight: NORMAL_WEIGHT,
        uv_weight: UV_WEIGHT,
        skin_weight: SKIN_WEIGHT,
    };

    /// The attribute weights of the simplification, normal first.
    pub(super) fn weights(&self) -> [f32; ATTRIBUTES] {
        std::array::from_fn(|lane| {
            if lane < NORMAL {
                self.normal_weight
            } else if lane < NORMAL + UV {
                self.uv_weight
            } else {
                self.skin_weight
            }
        })
    }
}

/// Per-vertex skinning the simplification keeps close to the source: the
/// joint indices and weights of the engine's skinning lanes, one value
/// per lane entry each (see [`DagAttributes::skin`]). The build fails
/// closed (an empty DAG) when a lane has another count than the
/// positions, a weight is not finite or negative, or a vertex's weights
/// sum to nothing: the runtime skinning fallbacks for such lanes have no
/// bind-pose meaning to simplify against.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DagSkin<'a> {
    /// Joint index of each of the four influences per vertex.
    pub joints: &'a [[u16; SKIN_LANES]],
    /// Influence weight of each joint per vertex.
    pub weights: &'a [[f32; SKIN_LANES]],
}

impl DagSkin<'_> {
    /// Whether both lanes hold one entry per position (`count`) and
    /// every weight is finite, nonnegative and part of a nonzero sum.
    pub(super) fn valid(&self, count: usize) -> bool {
        self.joints.len() == count
            && self.weights.len() == count
            && self.weights.iter().all(|weights| {
                weights.iter().all(|lane| lane.is_finite() && *lane >= 0.0)
                    && weights.iter().sum::<f32>() > 0.0
            })
    }

    /// The joint carrying the largest weight of `vertex` (the lowest
    /// lane on a tie): the joint a collapse must not cross away from.
    pub(super) fn dominant(&self, vertex: usize) -> u16 {
        let weights = self.weights[vertex];
        let lane = weights.iter().enumerate().fold(
            0,
            |best, (lane, &weight)| if weight > weights[best] { lane } else { best },
        );
        self.joints[vertex][lane]
    }
}

/// Per-vertex attributes the simplification keeps close to the source, one
/// value per position each (see
/// [`ClusterDag::build_with_attributes`](crate::cluster_dag::ClusterDag::build_with_attributes)).
#[derive(Debug, Clone, Copy, Default)]
pub struct DagAttributes<'a> {
    /// Unit normals.
    pub normals: Option<&'a [[f32; 3]]>,
    /// Texture coordinates.
    pub uvs: Option<&'a [[f32; 2]]>,
    /// Skinning lanes; see [`DagSkin`].
    pub skin: Option<DagSkin<'a>>,
}

impl DagAttributes<'_> {
    /// Whether any attribute is given.
    pub(super) fn any(&self) -> bool {
        self.normals.is_some() || self.uvs.is_some() || self.skin.is_some()
    }

    /// One [`Corner`] per position, attributes left at zero where absent
    /// (a constant adds no error); [`None`] when an attribute has another
    /// count than `positions` or a value that is not finite.
    pub(super) fn corners(&self, positions: &[Point]) -> Option<Vec<Corner>> {
        let fits = |count: Option<usize>| count.is_none_or(|count| count == positions.len());
        let finite = self.normals.into_iter().flatten().flatten();
        let finite = finite.chain(self.uvs.into_iter().flatten().flatten());
        let valid = fits(self.normals.map(<[_]>::len))
            && fits(self.uvs.map(<[_]>::len))
            && self
                .skin
                .is_none_or(|skin| skin.valid(positions.len()));
        if !(valid && finite.copied().all(f32::is_finite)) {
            return None;
        }
        let normal = |vertex: usize| {
            self.normals
                .map_or([0.0; NORMAL], |normals| normals[vertex])
        };
        let uv = |vertex: usize| self.uvs.map_or([0.0; UV], |uvs| uvs[vertex]);
        let skin = |vertex: usize| {
            self.skin
                .map_or([0.0; SKIN_LANES], |skin| skin.weights[vertex])
        };
        let corner = |(vertex, &position): (usize, &Point)| {
            let (normal, uv, skin) = (normal(vertex), uv(vertex), skin(vertex));
            let attributes = std::array::from_fn(|lane| {
                if lane < NORMAL {
                    normal[lane]
                } else if lane < NORMAL + UV {
                    uv[lane - NORMAL]
                } else {
                    skin[lane - NORMAL - UV]
                }
            });
            Corner {
                position,
                attributes,
            }
        };
        Some(positions.iter().enumerate().map(corner).collect())
    }
}

/// One vertex as the simplification sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Corner {
    /// Position in object space.
    pub(super) position: Point,
    /// The normal, the texture coordinates, then the skinning weights.
    pub(super) attributes: [f32; ATTRIBUTES],
}

impl Vertex<ATTRIBUTES> for Corner {
    fn pos(&self) -> Point {
        self.position
    }

    fn attrs(&self) -> [f32; ATTRIBUTES] {
        self.attributes
    }
}
