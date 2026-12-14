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

/// Attribute values per vertex the simplification sees: the normal, then
/// the texture coordinates.
pub(super) const ATTRIBUTES: usize = 5;

/// Components of a normal.
const NORMAL: usize = 3;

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
    };

    /// The attribute weights of the simplification, normal first.
    pub(super) fn weights(&self) -> [f32; ATTRIBUTES] {
        std::array::from_fn(|lane| {
            if lane < NORMAL {
                self.normal_weight
            } else {
                self.uv_weight
            }
        })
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
}

impl DagAttributes<'_> {
    /// Whether any attribute is given.
    pub(super) fn any(&self) -> bool {
        self.normals.is_some() || self.uvs.is_some()
    }

    /// One [`Corner`] per position, attributes left at zero where absent
    /// (a constant adds no error); [`None`] when an attribute has another
    /// count than `positions` or a value that is not finite.
    pub(super) fn corners(&self, positions: &[Point]) -> Option<Vec<Corner>> {
        let fits = |count: Option<usize>| count.is_none_or(|count| count == positions.len());
        let finite = self.normals.into_iter().flatten().flatten();
        let finite = finite.chain(self.uvs.into_iter().flatten().flatten());
        let valid = fits(self.normals.map(<[_]>::len)) && fits(self.uvs.map(<[_]>::len));
        if !(valid && finite.copied().all(f32::is_finite)) {
            return None;
        }
        let normal = |vertex: usize| {
            self.normals
                .map_or([0.0; NORMAL], |normals| normals[vertex])
        };
        let uv = |vertex: usize| {
            self.uvs
                .map_or([0.0; ATTRIBUTES - NORMAL], |uvs| uvs[vertex])
        };
        let corner = |(vertex, &position): (usize, &Point)| {
            let (normal, uv) = (normal(vertex), uv(vertex));
            let attributes = std::array::from_fn(|lane| match lane.checked_sub(NORMAL) {
                None => normal[lane],
                Some(lane) => uv[lane],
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
    /// The normal, then the texture coordinates.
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
