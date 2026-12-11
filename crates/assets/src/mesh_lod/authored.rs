//! Authored detail levels of a custom mesh (`MSFT_lod`, #126 step 3).

use std::sync::Arc;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// One authored coarser level of a custom mesh: its own triangle soup and
/// shading attributes, independent of the source mesh's vertices (glTF
/// `MSFT_lod` levels are separate meshes). Arrays follow the rules of
/// [`MeshAttributes`](crate::scene::MeshAttributes): a missing or
/// malformed lane is rebuilt by the consumer.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AuthoredLod {
    /// Vertex positions of the level.
    pub positions: Vec<[f32; 3]>,
    /// Triangle indices into [`Self::positions`].
    pub indices: Vec<u32>,
    /// Authored vertex normals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normals: Option<Vec<[f32; 3]>>,
    /// Authored texture coordinates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uvs: Option<Vec<[f32; 2]>>,
    /// Tangent direction and bitangent sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tangents: Option<Vec<[f32; 4]>>,
}

/// The authored coarser levels of one mesh, finest first, behind one
/// shared allocation: a frame's extraction clones the handle, never the
/// soups. Serialized as the plain list of levels.
#[derive(Debug, Clone, PartialEq)]
pub struct AuthoredLods(Arc<[AuthoredLod]>);

impl AuthoredLods {
    /// Levels kept at most: a renderer draws the source and up to three
    /// coarser levels.
    pub const MAX_LEVELS: usize = super::MAX_GENERATED_LEVELS;

    /// The first [`Self::MAX_LEVELS`] of `levels`, or `None` when there
    /// are none.
    #[must_use]
    pub fn new(mut levels: Vec<AuthoredLod>) -> Option<Self> {
        levels.truncate(Self::MAX_LEVELS);
        (!levels.is_empty()).then(|| Self(levels.into()))
    }

    /// The levels, finest first.
    #[must_use]
    pub fn levels(&self) -> &[AuthoredLod] {
        &self.0
    }

    /// Whether `other` is this very allocation (a clone of the handle).
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Serialize for AuthoredLods {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

/// Read through [`AuthoredLods::new`]: levels past the cap are dropped, and
/// an empty list is an error (no levels are written as an absent field).
impl<'de> Deserialize<'de> for AuthoredLods {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let levels = Vec::<AuthoredLod>::deserialize(deserializer)?;
        Self::new(levels).ok_or_else(|| D::Error::custom("authored LODs need at least one level"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(corner: f32) -> AuthoredLod {
        AuthoredLod {
            positions: vec![[0.0, 0.0, 0.0], [corner, 0.0, 0.0], [0.0, corner, 0.0]],
            indices: vec![0, 1, 2],
            uvs: Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
            ..AuthoredLod::default()
        }
    }

    #[test]
    fn levels_share_one_allocation_and_round_trip_as_a_list() {
        assert!(AuthoredLods::new(Vec::new()).is_none());
        let lods = AuthoredLods::new(vec![level(1.0), level(2.0)]).unwrap();
        let clone = lods.clone();
        assert!(clone.same(&lods));
        let text = ron::to_string(&lods).unwrap();
        assert!(text.starts_with('['), "a plain list: {text}");
        let back: AuthoredLods = ron::from_str(&text).unwrap();
        assert_eq!(back, lods);
        assert!(!back.same(&lods));
        assert_eq!(back.levels()[1].positions[1], [2.0, 0.0, 0.0]);
        assert!(back.levels()[0].normals.is_none());
    }

    #[test]
    fn levels_past_the_cap_are_dropped_and_an_empty_list_is_rejected() {
        let many = vec![level(1.0); AuthoredLods::MAX_LEVELS + 1];
        let lods = AuthoredLods::new(many.clone()).unwrap();
        assert_eq!(lods.levels().len(), AuthoredLods::MAX_LEVELS);
        let read: AuthoredLods = ron::to_string(&many)
            .map(|text| ron::from_str(&text).unwrap())
            .unwrap();
        assert_eq!(read, lods);
        assert!(ron::from_str::<AuthoredLods>("[]").is_err());
    }
}
