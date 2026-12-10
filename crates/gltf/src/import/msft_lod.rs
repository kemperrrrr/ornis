//! `MSFT_lod` (#126, step 3): authored coarser levels of a node's mesh.
//!
//! A node may list lower-detail nodes in `extensions.MSFT_lod.ids`, finest
//! first. Primitive `p` of the node's mesh gets primitive `p` of each listed
//! node's mesh as one level ([`ModelPrimitive::lods`](crate::ModelPrimitive::lods)),
//! imported by the same rules as any primitive. A level that cannot be
//! attached is counted in [`ImportStats::skipped_lods`](crate::ImportStats::skipped_lods)
//! and never in the primitive counters, since the base primitive imported.
//! `MSFT_screencoverage` (node extras) is ignored: the renderer picks levels
//! by its own screen sizes.

use gltf::Node;
use gltf::mesh::Mesh;

use super::Import;
use crate::LoadedMesh;

/// The extension name; [`crate::basis_extension::parse`] also strips it
/// from `extensionsRequired`, since the importer implements it.
pub(crate) const EXTENSION: &str = "MSFT_lod";

/// Document node indices listed by `node`'s `MSFT_lod.ids`, finest first;
/// `None` for an entry that is no index (or for a malformed `ids`).
fn lod_ids(node: &Node<'_>) -> Vec<Option<usize>> {
    let Some(ids) = node
        .extension_value(EXTENSION)
        .and_then(|value| value.get("ids"))
    else {
        return Vec::new();
    };
    match ids.as_array() {
        Some(ids) => ids
            .iter()
            .map(|id| id.as_u64().and_then(|id| usize::try_from(id).ok()))
            .collect(),
        None => vec![None],
    }
}

impl Import<'_> {
    /// Attaches the `MSFT_lod` levels of `node`, whose mesh primitive `p`
    /// became model primitive `imported[p]` (`None` when it was skipped).
    pub(super) fn attach_lods(&mut self, node: &Node<'_>, imported: &[Option<usize>]) {
        let document = self.document;
        for id in lod_ids(node) {
            let mesh = id
                .and_then(|id| document.nodes().nth(id))
                .and_then(|lod_node| lod_node.mesh());
            for (primitive, model_index) in imported.iter().enumerate() {
                let Some(model_index) = *model_index else {
                    continue;
                };
                let level = mesh
                    .as_ref()
                    .and_then(|mesh| self.import_level(mesh, primitive));
                match level {
                    Some(level) => {
                        self.primitives[model_index].lods.push(level);
                        self.stats.lod_levels += 1;
                    }
                    None => self.stats.skipped_lods += 1,
                }
            }
        }
    }

    /// Primitive `index` of the level `mesh`, imported like a primitive
    /// without touching the primitive counters (its skips are counted as
    /// a skipped level by the caller).
    fn import_level(&mut self, mesh: &Mesh<'_>, index: usize) -> Option<LoadedMesh> {
        let primitive = mesh.primitives().nth(index)?;
        let stats = self.stats.clone();
        let level = self.import_primitive(&primitive, &[], &[]);
        self.stats = stats;
        level.map(|(level, _material)| level)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::fixtures::{build_gltf, triangle};

    /// The triangle fixture whose node lists `ids` as its `MSFT_lod`
    /// levels, with extra nodes: 1 holds the triangle mesh, 2 a mesh whose
    /// primitive draws lines, 3 no mesh. None of them is in the scene.
    fn document(ids: Value) -> Vec<u8> {
        let mut doc: Value = serde_json::from_str(&build_gltf(&triangle())).unwrap();
        doc["extensionsUsed"] = json!(["MSFT_lod"]);
        let mut lines = doc["meshes"][0].clone();
        lines["primitives"][0]["mode"] = json!(1);
        doc["meshes"].as_array_mut().unwrap().push(lines);
        let nodes = doc["nodes"].as_array_mut().unwrap();
        nodes[0]["extensions"] = json!({"MSFT_lod": {"ids": ids}});
        nodes[0]["extras"] = json!({"MSFT_screencoverage": [0.5, 0.2, 0.1]});
        nodes.push(json!({"name": "lod-1", "mesh": 0}));
        nodes.push(json!({"name": "lod-lines", "mesh": 1}));
        nodes.push(json!({"name": "lod-empty"}));
        serde_json::to_vec(&doc).unwrap()
    }

    #[test]
    fn listed_levels_attach_to_the_primitive_and_bad_ones_are_counted() {
        let model = crate::load_slice(&document(json!([1, 2, 3, 99, 1]))).unwrap();
        assert_eq!(
            model.nodes.len(),
            1,
            "levels outside the scene are no nodes"
        );
        assert_eq!(model.primitives.len(), 1);
        let primitive = &model.primitives[0];
        assert_eq!(primitive.lods.len(), 2);
        for level in &primitive.lods {
            assert_eq!(level.positions, primitive.mesh.positions);
            assert_eq!(level.indices, primitive.mesh.indices);
        }
        assert_eq!(model.stats.lod_levels, 2);
        assert_eq!(model.stats.skipped_lods, 3);
        assert_eq!(model.stats.skipped_non_triangle, 0);
        assert_eq!((model.stats.primitives_total, model.stats.entities), (1, 1));
        assert!(!model.stats.is_clean());
    }

    #[test]
    fn a_required_msft_lod_still_imports() {
        let mut doc: Value = serde_json::from_slice(&document(json!([1]))).unwrap();
        doc["extensionsRequired"] = json!(["MSFT_lod"]);
        let model = crate::load_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert_eq!(model.primitives[0].lods.len(), 1);
    }

    #[test]
    fn without_or_with_malformed_ids_nothing_attaches() {
        let model = crate::load_slice(&build_gltf(&triangle()).into_bytes()).unwrap();
        assert!(model.primitives[0].lods.is_empty());
        assert_eq!(model.stats.lod_levels + model.stats.skipped_lods, 0);
        let model = crate::load_slice(&document(json!("one"))).unwrap();
        assert!(model.primitives[0].lods.is_empty());
        assert_eq!(model.stats.skipped_lods, 1);
        let model = crate::load_slice(&document(json!([1]))).unwrap();
        assert_eq!(model.primitives[0].lods.len(), 1);
        assert!(model.stats.is_clean());
    }
}
