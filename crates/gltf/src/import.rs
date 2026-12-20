//! Document traversal and primitive decoding behind [`load_slice`]/[`load_path`].

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use gltf::accessor::DataType;
use gltf::mesh::Semantic;
use gltf::mesh::util::{ReadIndices, ReadJoints, ReadTexCoords, ReadWeights};
use gltf::scene::Transform;
use gltf::{Buffer, Document, Gltf, Node, Primitive, Skin};

use crate::anim::{assemble_clips, node_to_joint_map};
use crate::base64;
use crate::geom::{self, Mat4};
use crate::model::{Model, ModelNode, ModelPrimitive, NodeIdx, transform_from_decomposed};
use crate::texture_sources::resolve_textures;
use crate::{
    ImportError, ImportStats, LoadedImage, LoadedJointRest, LoadedMaterial, LoadedMesh, LoadedSkin,
};

pub(crate) mod msft_lod;

/// Indices per triangle (flat soup alignment).
const TRIANGLE_VERTS: usize = 3;
/// Spatial components in a position / translation.
const VEC3_COMPONENTS: usize = 3;
/// Max joint influences per skinned vertex (glTF top-4 contract).
const MAX_INFLUENCES: usize = 4;
/// Matrix column/row count for bind poses.
const MAT4_DIM: usize = 4;
/// Weight-sum floor before normalize.
const NEAR_ZERO: f32 = 1e-6;

/// Bakes corner frames, duplicating every vertex attribute at tangent seams.
// qual:allow(complexity, max_cognitive=28) reason: "each attribute lane is remapped with the same seam split"
// qual:allow(complexity, max_function_lines=96) reason: "each attribute lane is remapped with the same seam split"
fn bake_tangents(mesh: &mut LoadedMesh) -> Result<(), ornis_texture::TangentError> {
    use ornis_texture::TangentError;

    let normals = mesh.resolved_normals();
    let uvs = mesh.resolved_uvs();
    let corners =
        ornis_texture::mikktspace_corner_tangents(&mesh.positions, &normals, &uvs, &mesh.indices)?;
    let count = mesh.positions.len();
    let mut tangents =
        ornis_texture::try_mikktspace_tangents(&mesh.positions, &normals, &uvs, &[])?;
    let mut assigned = vec![false; count];
    let mut origins: Vec<usize> = (0..count).collect();
    let mut by_frame = HashMap::new();
    let mut indices = Vec::with_capacity(mesh.indices.len());
    for (&index, tangent) in mesh.indices.iter().zip(corners) {
        let origin = index as usize;
        // Canonicalize signed zero so equivalent tangents do not split.
        let key = (
            index,
            tangent.map(|v| if v == 0.0 { 0 } else { v.to_bits() }),
        );
        let new_index = if let Some(&known) = by_frame.get(&key) {
            known
        } else {
            let new_index = if assigned[origin] {
                let new_index =
                    u32::try_from(origins.len()).map_err(|_| TangentError::InvalidMesh)?;
                origins.push(origin);
                tangents.push(tangent);
                new_index
            } else {
                assigned[origin] = true;
                tangents[origin] = tangent;
                index
            };
            by_frame.insert(key, new_index);
            new_index
        };
        indices.push(new_index);
    }
    if origins.len() != count {
        // An absent POSITION delta represents no contribution; a malformed
        // nonempty lane cannot safely be duplicated.
        if mesh.joints.as_ref().is_some_and(|lane| lane.len() != count)
            || mesh
                .weights
                .as_ref()
                .is_some_and(|lane| lane.len() != count)
            || mesh.morph_targets.iter().any(|target| {
                (!target.positions.is_empty() && target.positions.len() != count)
                    || target
                        .normals
                        .as_ref()
                        .is_some_and(|lane| lane.len() != count)
                    || target
                        .tangents
                        .as_ref()
                        .is_some_and(|lane| lane.len() != count)
            })
        {
            return Err(TangentError::InvalidMesh);
        }
        mesh.positions = remap(&mesh.positions, &origins);
        // Freeze resolved attributes: recomputing after a split changes normals.
        mesh.normals = Some(remap(&normals, &origins));
        mesh.uvs = Some(remap(&uvs, &origins));
        if let Some(joints) = &mut mesh.joints {
            *joints = remap(joints, &origins);
        }
        if let Some(weights) = &mut mesh.weights {
            *weights = remap(weights, &origins);
        }
        for target in &mut mesh.morph_targets {
            if !target.positions.is_empty() {
                target.positions = remap(&target.positions, &origins);
            }
            if let Some(normals) = &mut target.normals {
                *normals = remap(normals, &origins);
            }
            if let Some(tangents) = &mut target.tangents {
                *tangents = remap(tangents, &origins);
            }
        }
    }
    mesh.indices = indices;
    mesh.tangents = Some(tangents);
    Ok(())
}

fn remap<T: Copy>(values: &[T], origins: &[usize]) -> Vec<T> {
    origins.iter().map(|&index| values[index]).collect()
}

/// Parses a `.glb` or `.gltf` document held in memory.
///
/// `.glb` (binary chunk) and embedded `data:` buffers resolve directly;
/// external buffer URIs fail with [`ImportError::ExternalBuffer`] — this
/// entry point never touches the filesystem, retry with [`load_path`].
/// Scene choice is the glTF default scene, else the first scene.
///
/// # Errors
///
/// [`ImportError::Parse`] on malformed bytes, [`ImportError::NoScene`] on a
/// sceneless document, or buffer errors as documented per variant. A failed
/// tangent bake is recorded on the mesh without failing the import.
pub fn load_slice(bytes: &[u8]) -> Result<Model, ImportError> {
    let parsed = crate::basis_extension::parse(bytes)?;
    let gltf = &parsed.gltf;
    let buffers = resolve_buffers(gltf, None)?;
    let images = resolve_textures(&parsed, &buffers, None)?;
    import_gltf(gltf, &buffers, &images)
}

/// Loads a `.glb` or `.gltf` file; sibling buffer URIs resolve against the
/// parent directory, `data:` URIs decode inline.
///
/// Absolute paths and remote schemes are rejected — a geometry loader has no
/// business fetching the network; vendor the buffers next to the asset.
///
/// # Errors
///
/// Same as [`load_slice`], plus [`ImportError::Io`] for unreadable files.
pub fn load_path(path: &Path) -> Result<Model, ImportError> {
    let bytes = std::fs::read(path)?;
    let parsed = crate::basis_extension::parse(&bytes)?;
    let gltf = &parsed.gltf;
    let parent = path.parent();
    let buffers = resolve_buffers(gltf, parent)?;
    let images = resolve_textures(&parsed, &buffers, parent)?;
    import_gltf(gltf, &buffers, &images)
}

/// Resolves every document buffer to owned bytes.
///
/// `base_dir` gates external URIs: `None` (i.e. [`load_slice`]) rejects them
/// with [`ImportError::ExternalBuffer`]; `Some` (i.e. [`load_path`]) joins
/// relative URIs under it. `data:` URIs decode inline in both modes.
fn resolve_buffers(gltf: &Gltf, base_dir: Option<&Path>) -> Result<Vec<Vec<u8>>, ImportError> {
    let mut buffers = Vec::with_capacity(gltf.document.buffers().len());
    for buffer in gltf.document.buffers() {
        let data = match buffer.source() {
            gltf::buffer::Source::Bin => gltf.blob.clone().ok_or(ImportError::MissingBlob)?,
            gltf::buffer::Source::Uri(uri) if is_data_uri(uri) => decode_data_uri(uri)?,
            gltf::buffer::Source::Uri(uri) => {
                let base = base_dir
                    .ok_or_else(|| ImportError::ExternalBuffer(std::path::PathBuf::from(uri)))?;
                std::fs::read(resolve_local_uri(base, uri)?)?
            }
        };
        if data.len() < buffer.length() {
            return Err(ImportError::BufferTooShort {
                index: buffer.index(),
                expected: buffer.length(),
                actual: data.len(),
            });
        }
        buffers.push(data);
    }
    Ok(buffers)
}

/// True for `data:...;base64,...` URIs (any media type).
pub(crate) fn is_data_uri(uri: &str) -> bool {
    uri.starts_with("data:") && uri.contains(";base64,")
}

/// Extracts and decodes the payload after the first comma.
pub(crate) fn decode_data_uri(uri: &str) -> Result<Vec<u8>, ImportError> {
    let payload = uri.split_once(',').map_or("", |(_, after)| after);
    base64::decode(payload).map_err(|_| ImportError::InvalidDataUri {
        head: short_head(uri),
    })
}

/// Rejects remote schemes before any filesystem access.
pub(crate) fn reject_remote_uri(uri: &str) -> Result<(), ImportError> {
    if uri.contains("://") || uri.starts_with("//") || uri.starts_with("data:") {
        return Err(ImportError::ExternalBuffer(std::path::PathBuf::from(uri)));
    }
    Ok(())
}

/// Resolves a relative glTF URI to a file strictly inside `base`.
///
/// The URI is percent-decoded first (`my%20file.bin` → `my file.bin`, per
/// the glTF spec URIs are RFC 3986 references), then confined: remote
/// schemes stay [`ImportError::ExternalBuffer`]; absolute paths (`/x`,
/// `\\x`, `C:\x`), any `..` segment and NUL bytes are
/// [`ImportError::UnsafeUri`] — a file can never reach outside its own
/// directory (subdirectories are fine).
///
/// # Errors
///
/// [`ImportError::ExternalBuffer`] for remote schemes,
/// [`ImportError::UnsafeUri`] for escaping or undecodable URIs.
pub(crate) fn resolve_local_uri(base: &Path, uri: &str) -> Result<PathBuf, ImportError> {
    reject_remote_uri(uri)?;
    let unsafe_uri = |reason: &'static str| ImportError::UnsafeUri {
        uri: short_head(uri),
        reason,
    };
    let decoded = percent_decode(uri).ok_or_else(|| unsafe_uri("invalid percent-encoding"))?;
    if decoded.is_empty() {
        return Err(unsafe_uri("empty path"));
    }
    if decoded.contains('\0') {
        return Err(unsafe_uri("NUL byte"));
    }
    let bytes = decoded.as_bytes();
    let has_drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    if decoded.starts_with('/') || decoded.starts_with('\\') || has_drive {
        return Err(unsafe_uri("absolute path"));
    }
    if decoded.split(['/', '\\']).any(|segment| segment == "..") {
        return Err(unsafe_uri("parent-directory segment"));
    }
    let relative = Path::new(&decoded);
    if relative
        .components()
        .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(unsafe_uri("non-relative component"));
    }
    Ok(base.join(relative))
}

/// Decodes `%XX` escapes; `None` on a truncated/non-hex escape or when the
/// decoded bytes are not UTF-8.
fn percent_decode(uri: &str) -> Option<String> {
    let bytes = uri.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3)?;
            let hex = std::str::from_utf8(hex).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// First 48 characters of a URI for error messages (URIs can be megabytes).
pub(crate) fn short_head(uri: &str) -> String {
    uri.chars().take(48).collect()
}

/// Traverses the picked scene and keeps the node tree (local TRS, parents,
/// mesh-less nodes included).
fn import_gltf(
    gltf: &Gltf,
    buffers: &[Vec<u8>],
    images: &[LoadedImage],
) -> Result<Model, ImportError> {
    let document = &gltf.document;
    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or(ImportError::NoScene)?;
    let mut import = Import::new(document, buffers, images, parent_map(document));
    for node in scene.nodes() {
        import.visit_node(&node, None);
    }
    if import.truncated_influences {
        eprintln!(
            "ornis-gltf: scene '{}' keeps the top-4 influences per vertex \
             (>4 nonzero weights across JOINTS_n/WEIGHTS_n sets are truncated)",
            scene.name().unwrap_or("scene")
        );
    }
    let node_to_joint = node_to_joint_map(document);
    let (skel_clips, anim_clips) = assemble_clips(
        document,
        buffers,
        &node_to_joint,
        &import.doc_to_model,
        &mut import.stats,
    );
    Ok(Model {
        name: scene.name().unwrap_or("scene").to_string(),
        nodes: import.nodes,
        roots: import.roots,
        primitives: import.primitives,
        skins: import.skins,
        skel_clips,
        anim_clips,
        stats: import.stats,
    })
}

/// Child → parent node index over the whole document (one walk; skins
/// resolve joint parents through it without re-traversing per skin).
fn parent_map(document: &Document) -> HashMap<usize, usize> {
    let mut map = HashMap::new();
    for node in document.nodes() {
        for child in node.children() {
            map.insert(child.index(), node.index());
        }
    }
    map
}

/// Traversal state: node tree, primitives, and counters.
struct Import<'a> {
    /// The document (the `MSFT_lod` levels name nodes outside the scene).
    document: &'a Document,
    /// Resolved buffer bytes indexed by document buffer index.
    buffers: &'a [Vec<u8>],
    /// Resolved image pixels indexed by document image index.
    images: &'a [LoadedImage],
    /// Scene nodes in topological (preorder) order.
    nodes: Vec<ModelNode>,
    /// Scene roots, in glTF scene order.
    roots: Vec<NodeIdx>,
    /// Imported primitives, in traversal order.
    primitives: Vec<ModelPrimitive>,
    /// glTF document node index → [`NodeIdx`].
    doc_to_model: HashMap<usize, NodeIdx>,
    /// Document nodes already placed (a second parent edge is a cycle or a
    /// shared child; the first parent wins and the walk does not recurse).
    seen: HashSet<usize>,
    /// Resolved skins in first-use order (see [`Model::skins`]).
    skins: Vec<LoadedSkin>,
    /// Document skin index → [`Import::skins`] position.
    skin_index: HashMap<usize, usize>,
    /// Child → parent node index over the whole document.
    parents: HashMap<usize, usize>,
    /// Whether any vertex lost nonzero influences to the top-4 cap
    /// (reported once per load, never per frame).
    truncated_influences: bool,
    /// Counters (see the crate skip-rules table).
    stats: ImportStats,
}

impl<'a> Import<'a> {
    /// Borrows resolved buffers and images for one traversal.
    fn new(
        document: &'a Document,
        buffers: &'a [Vec<u8>],
        images: &'a [LoadedImage],
        parents: HashMap<usize, usize>,
    ) -> Self {
        Self {
            document,
            buffers,
            images,
            nodes: Vec::new(),
            roots: Vec::new(),
            primitives: Vec::new(),
            doc_to_model: HashMap::new(),
            seen: HashSet::new(),
            skins: Vec::new(),
            skin_index: HashMap::new(),
            parents,
            truncated_influences: false,
            stats: ImportStats::default(),
        }
    }

    /// Visits a node: records local TRS and parent, attaches primitives,
    /// then recurses into children. Mesh-less nodes are kept.
    ///
    /// A node already placed (cycle, or a child listed twice) is skipped
    /// so the walk stays finite and parent indices stay topological.
    fn visit_node(&mut self, node: &Node<'_>, parent: Option<NodeIdx>) {
        if !self.seen.insert(node.index()) {
            return;
        }
        self.stats.nodes_visited += 1;
        let index = NodeIdx(self.nodes.len() as u32);
        self.doc_to_model.insert(node.index(), index);
        if parent.is_none() {
            self.roots.push(index);
        }
        let skin = node.skin().and_then(|skin| self.resolve_skin(&skin));
        self.nodes.push(ModelNode {
            name: node.name().map(str::to_string),
            parent,
            local: local_transform(node),
            primitives: Vec::new(),
            skin,
        });
        if let Some(mesh) = node.mesh() {
            // Per-mesh morph defaults + target names shared by all primitives.
            let mesh_weights = mesh.weights().unwrap_or(&[]);
            let target_names = read_target_names(&mesh);
            // Model primitive of each mesh primitive, for `MSFT_lod`.
            let mut imported = Vec::new();
            for primitive in mesh.primitives() {
                self.stats.primitives_total += 1;
                let loaded = self.import_primitive(&primitive, mesh_weights, &target_names);
                imported.push(loaded.map(|(loaded_mesh, material)| {
                    self.stats.entities += 1;
                    let primitive_index = self.primitives.len();
                    self.primitives.push(ModelPrimitive {
                        node: index,
                        mesh: loaded_mesh,
                        material,
                        lods: Vec::new(),
                    });
                    self.nodes[index.index()].primitives.push(primitive_index);
                    primitive_index
                }));
            }
            self.attach_lods(node, &imported);
        }
        for child in node.children() {
            self.visit_node(&child, Some(index));
        }
    }

    /// The positions and validated triangle indices of a triangle-list
    /// `primitive`, or a counted skip.
    fn read_soup(&mut self, primitive: &Primitive<'_>) -> Option<Soup> {
        if primitive.mode() != gltf::mesh::Mode::Triangles {
            self.stats.skipped_non_triangle += 1;
            return None;
        }
        // Local buffer alias: the reader closure below must not capture
        // `self` (later counter writes would collide with that borrow).
        let buffers = self.buffers;
        let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
        // Count guards before any read: the reader backend panics on empty
        // slices, and an empty soup is a skip either way.
        let positions_count = primitive
            .get(&Semantic::Positions)
            .map_or(0, |accessor| accessor.count());
        let indices_count = primitive
            .indices()
            .map_or(positions_count, |accessor| accessor.count());
        if positions_count == 0 || indices_count == 0 {
            self.stats.skipped_empty += 1;
            return None;
        }
        let Some(read_positions) = reader.read_positions() else {
            self.stats.skipped_no_position += 1;
            return None;
        };
        let positions: Vec<[f32; VEC3_COMPONENTS]> = read_positions.collect();
        let flat: Vec<u32> = match reader.read_indices() {
            Some(indices) => collect_indices(indices),
            None => (0..positions.len() as u32).collect(),
        };
        if positions.is_empty() || flat.is_empty() {
            self.stats.skipped_empty += 1;
            return None;
        }
        // Typed validation: chunk through `Triangle::from_raw`, then check
        // triple alignment and vertex range via `TriIndex::index`.
        if !flat.len().is_multiple_of(TRIANGLE_VERTS) {
            self.stats.skipped_bad_index += 1;
            return None;
        }
        let triangles: Vec<crate::Triangle> = flat
            .chunks_exact(TRIANGLE_VERTS)
            .map(|c| crate::Triangle::from_raw([c[0], c[1], c[2]]))
            .collect();
        if triangles
            .iter()
            .flat_map(|t| t.as_u32())
            .any(|index| crate::TriIndex::from_raw(index).index() >= positions.len())
        {
            self.stats.skipped_bad_index += 1;
            return None;
        }
        let indices: Vec<u32> = triangles.iter().flat_map(|t| t.as_u32()).collect();
        Some((positions, indices))
    }

    /// Decodes one primitive, or counts a skip (never a stub).
    ///
    /// Skinned primitives (`JOINTS_0`/`WEIGHTS_0`) import like classic ones
    /// plus the influence arrays; only malformed skin attributes skip the
    /// primitive ([`ImportStats::skipped_skinned`]). Pose stays on the node.
    fn import_primitive(
        &mut self,
        primitive: &Primitive<'_>,
        mesh_weights: &[f32],
        target_names: &[String],
    ) -> Option<(LoadedMesh, LoadedMaterial)> {
        let (positions, indices) = self.read_soup(primitive)?;
        let buffers = self.buffers;
        let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
        let skinned = primitive
            .attributes()
            .any(|(semantic, _)| matches!(semantic, Semantic::Joints(_) | Semantic::Weights(_)));
        let vertex_count = positions.len();
        let influences = if skinned {
            match read_influences(primitive, &reader, vertex_count) {
                Some((joints, weights, truncated)) => {
                    self.truncated_influences |= truncated;
                    Some((joints, weights))
                }
                None => {
                    self.stats.skipped_skinned += 1;
                    return None;
                }
            }
        } else {
            None
        };
        let (normals, uvs, authored_tangents) = read_shading(&reader, vertex_count);
        // Authored tangents are kept. A missing `TANGENT` is baked only when
        // the primitive has a normal map; otherwise the 16 bytes per vertex
        // are wasted, and `resolved_tangents` still bakes on demand.
        let generate_tangents =
            authored_tangents.is_none() && primitive.material().normal_texture().is_some();
        let (joints, weights) = influences.unzip();
        // Morph targets ("blend shapes"): per-vertex deltas relative to the
        // base soup; read verbatim, missing lanes read as no contribution.
        // `mesh.weights` are per-mesh defaults; `mesh.extras.targetNames`.
        let morph_targets: Vec<crate::LoadedMorphTarget> =
            reader
                .read_morph_targets()
                .map(|(positions, normals, tangents)| {
                    let positions = positions.map(Iterator::collect).unwrap_or_default();
                    let normals =
                        normals
                            .map(Iterator::collect)
                            .filter(|n: &Vec<[f32; VEC3_COMPONENTS]>| {
                                !n.is_empty() && n.len() == vertex_count
                            });
                    let tangents = tangents.map(Iterator::collect).filter(
                        |t: &Vec<[f32; VEC3_COMPONENTS]>| !t.is_empty() && t.len() == vertex_count,
                    );
                    crate::LoadedMorphTarget {
                        positions,
                        normals,
                        tangents,
                    }
                })
                .collect();
        let target_count = morph_targets.len();
        let mut morph_weights = mesh_weights.to_vec();
        morph_weights.resize(target_count, 0.0);
        morph_weights.truncate(target_count);
        let target_names = target_names.to_vec();
        let mut mesh = LoadedMesh {
            positions,
            indices,
            normals,
            uvs,
            joints,
            weights,
            morph_targets,
            morph_weights,
            target_names,
            tangents: authored_tangents,
            textured_view: crate::TexturedView::NotRequired,
        };
        if generate_tangents {
            let mut view = mesh.clone();
            mesh.textured_view = match bake_tangents(&mut view) {
                Ok(()) => crate::TexturedView::Ready(Box::new(view)),
                Err(error) => crate::TexturedView::Failed(error),
            };
        }
        Some((mesh, read_material(primitive, self.images)))
    }

    /// Resolves a node skin to the scene-level [`LoadedSkin`] table,
    /// memoizing by document skin index.
    ///
    /// Returns [`None`] (unskinned entity) when the skin carries no joints;
    /// the vertex influences above are still imported, so the wiring fails
    /// honestly at skeleton build time instead of reading a stub topology.
    fn resolve_skin(&mut self, skin: &Skin<'_>) -> Option<usize> {
        if let Some(&known) = self.skin_index.get(&skin.index()) {
            return Some(known);
        }
        let loaded = load_skin(skin, self.buffers, &self.parents)?;
        self.skins.push(loaded);
        let position = self.skins.len() - 1;
        self.skin_index.insert(skin.index(), position);
        Some(position)
    }
}

/// Resolves one `skins[]` element: joint parents from the node hierarchy,
/// bind inverses verbatim (identity fallback), joint names for diagnostics.
///
/// Returns [`None`] when the skin names no joints (nothing to sample).
fn load_skin(
    skin: &Skin<'_>,
    buffers: &[Vec<u8>],
    parents: &HashMap<usize, usize>,
) -> Option<LoadedSkin> {
    let joints: Vec<Node<'_>> = skin.joints().collect();
    if joints.is_empty() {
        return None;
    }
    let order: HashMap<usize, usize> = joints
        .iter()
        .enumerate()
        .map(|(position, node)| (node.index(), position))
        .collect();
    let parents = joints
        .iter()
        .map(|node| {
            parents
                .get(&node.index())
                .and_then(|parent| order.get(parent))
                .map_or(-1, |&position| position as i32)
        })
        .collect();
    let inverse_bind = skin
        .reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice))
        .read_inverse_bind_matrices()
        .map(Iterator::collect)
        .filter(|matrices: &Vec<[[f32; MAT4_DIM]; MAT4_DIM]>| matrices.len() == joints.len())
        .unwrap_or_else(|| vec![identity_bind(); joints.len()]);
    let joint_names = joints
        .iter()
        .map(|node| {
            node.name()
                .map(str::to_string)
                .unwrap_or_else(|| format!("joint_{}", node.index()))
        })
        .collect();
    let rest = joints
        .iter()
        .map(|node| {
            let (translation, rotation, scale) = geom::decompose(&local_matrix(&node.transform()));
            LoadedJointRest {
                translation,
                rotation,
                scale,
            }
        })
        .collect();
    Some(LoadedSkin {
        parents,
        inverse_bind,
        joint_names,
        rest,
    })
}

/// Column-major identity bind matrix (glTF layout, `m[col][row]`).
fn identity_bind() -> [[f32; MAT4_DIM]; MAT4_DIM] {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Decoded skin influences: per-vertex top-4 joints plus normalized
/// weights, and whether any nonzero influence was truncated.
type SkinInfluences = (Vec<[u16; MAX_INFLUENCES]>, Vec<[f32; MAX_INFLUENCES]>, bool);

/// Reads and merges all dense influence sets from `0` into top-4 `u16`
/// joints plus normalized `f32` weights (design §4.3).
///
/// Returns the per-vertex arrays plus whether any nonzero influence was
/// truncated. [`None`] = malformed skin attributes (missing set 0, vertex
/// count or component-width mismatch): the caller skips the primitive.
///
/// Width guards precede every `read_joints`/`read_weights` call: those
/// backends hit `unreachable!()` on unexpected component types, so a
/// hostile file must fail here as a skip, never as a panic.
fn read_influences<'a, 's, F>(
    primitive: &Primitive<'a>,
    reader: &gltf::mesh::Reader<'a, 's, F>,
    vertex_count: usize,
) -> Option<SkinInfluences>
where
    F: Clone + Fn(Buffer<'a>) -> Option<&'s [u8]>,
{
    if !valid_influence_set(primitive, 0) {
        return None;
    }
    let mut pairs: Vec<Vec<(u16, f32)>> = vec![Vec::new(); vertex_count];
    for set in 0u32..(MAX_INFLUENCES as u32) {
        if primitive.get(&Semantic::Joints(set)).is_none() {
            break;
        }
        if !valid_influence_set(primitive, set) {
            return None;
        }
        let joints = read_joint_set(reader, set)?;
        let weights = read_weight_set(reader, set)?;
        if joints.len() != vertex_count || weights.len() != vertex_count {
            return None;
        }
        for (slot, (joint, weight)) in joints.into_iter().zip(weights).enumerate() {
            for lane in 0..MAX_INFLUENCES {
                pairs[slot].push((joint[lane], weight[lane]));
            }
        }
    }
    let mut truncated = false;
    let mut out_joints = Vec::with_capacity(vertex_count);
    let mut out_weights = Vec::with_capacity(vertex_count);
    for mut slot in pairs {
        // Heaviest first; the sort is stable, so ties keep set order.
        slot.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        truncated |= slot
            .iter()
            .skip(MAX_INFLUENCES)
            .any(|&(_, weight)| weight > 0.0);
        let mut joints = [0u16; MAX_INFLUENCES];
        let mut weights = [0.0f32; MAX_INFLUENCES];
        for (lane, (joint, weight)) in slot.into_iter().take(MAX_INFLUENCES).enumerate() {
            joints[lane] = joint;
            weights[lane] = weight;
        }
        out_joints.push(joints);
        out_weights.push(normalize_weights(weights));
    }
    Some((out_joints, out_weights, truncated))
}

/// Whether both influence accessors of `set` exist with decodable widths
/// (`u8`/`u16` joints, `u8`/`u16`/`f32` weights).
fn valid_influence_set(primitive: &Primitive<'_>, set: u32) -> bool {
    let joints = primitive
        .get(&Semantic::Joints(set))
        .is_some_and(|accessor| matches!(accessor.data_type(), DataType::U8 | DataType::U16));
    let weights = primitive
        .get(&Semantic::Weights(set))
        .is_some_and(|accessor| {
            matches!(
                accessor.data_type(),
                DataType::U8 | DataType::U16 | DataType::F32
            )
        });
    joints && weights
}

/// Decodes one joint set to `u16` (widths pre-checked by
/// [`valid_influence_set`]).
fn read_joint_set<'a, 's, F>(
    reader: &gltf::mesh::Reader<'a, 's, F>,
    set: u32,
) -> Option<Vec<[u16; 4]>>
where
    F: Clone + Fn(Buffer<'a>) -> Option<&'s [u8]>,
{
    match reader.read_joints(set)? {
        ReadJoints::U8(iter) => Some(iter.map(|joint| joint.map(u16::from)).collect()),
        ReadJoints::U16(iter) => Some(iter.collect()),
    }
}

/// Decodes one weight set to `f32` (widths pre-checked by
/// [`valid_influence_set`]).
///
/// Integer storage scales exactly like the `gltf` crate's own `into_f32`
/// cast (`u8 / 255`, `u16 / 65535`); that adapter cannot be built here
/// (`CastingIter::new` is crate-private), so the scale is spelled out.
fn read_weight_set<'a, 's, F>(
    reader: &gltf::mesh::Reader<'a, 's, F>,
    set: u32,
) -> Option<Vec<[f32; 4]>>
where
    F: Clone + Fn(Buffer<'a>) -> Option<&'s [u8]>,
{
    match reader.read_weights(set)? {
        ReadWeights::U8(iter) => Some(
            iter.map(|weight| weight.map(|slot| f32::from(slot) / 255.0))
                .collect(),
        ),
        ReadWeights::U16(iter) => Some(
            iter.map(|weight| weight.map(|slot| f32::from(slot) / 65535.0))
                .collect(),
        ),
        ReadWeights::F32(iter) => Some(iter.collect()),
    }
}

/// Canonical per-vertex weights: a finite positive sum normalizes,
/// otherwise the full weight falls back to the first slot (mirrors the
/// animation canonical rule — joints are untouched).
fn normalize_weights(weights: [f32; MAX_INFLUENCES]) -> [f32; MAX_INFLUENCES] {
    let finite = weights.iter().all(|slot| slot.is_finite());
    let sum: f32 = weights.iter().sum();
    if finite && sum > NEAR_ZERO {
        [
            weights[0] / sum,
            weights[1] / sum,
            weights[2] / sum,
            weights[3] / sum,
        ]
    } else {
        [1.0, 0.0, 0.0, 0.0]
    }
}

/// Local node TRS. An explicit matrix is decomposed (mirror bakes into
/// scale, same as the old world-matrix flattener).
fn local_transform(node: &Node<'_>) -> ornis_core::Transform {
    transform_from_decomposed(geom::decompose(&local_matrix(&node.transform())))
}

/// Local node matrix: TRS composes through the crate convention, an
/// explicit matrix passes through verbatim.
pub(crate) fn local_matrix(transform: &Transform) -> Mat4 {
    match *transform {
        Transform::Matrix { matrix } => matrix,
        Transform::Decomposed {
            translation,
            rotation,
            scale,
        } => geom::mat_from_trs(translation, rotation, scale),
    }
}

/// Scalar PBR factors plus decoded texture slots; untextured slots are `None`.
fn read_material(primitive: &Primitive<'_>, images: &[LoadedImage]) -> LoadedMaterial {
    let material = primitive.material();
    let pbr = material.pbr_metallic_roughness();
    let base = pbr.base_color_factor();
    let normal = material.normal_texture();
    let occlusion = material.occlusion_texture();
    LoadedMaterial {
        base_color: [base[0], base[1], base[2]],
        metallic: pbr.metallic_factor(),
        roughness: pbr.roughness_factor(),
        emission: material.emissive_factor(),
        normal_scale: normal.as_ref().map(|info| info.scale()).unwrap_or(1.0),
        occlusion_strength: occlusion
            .as_ref()
            .map(|info| info.strength())
            .unwrap_or(1.0),
        textures: crate::LoadedTextures {
            base_color_texture: texture_image(
                images,
                pbr.base_color_texture().map(|info| info.texture()),
            ),
            metallic_roughness_texture: texture_image(
                images,
                pbr.metallic_roughness_texture().map(|info| info.texture()),
            ),
            emissive_texture: texture_image(
                images,
                material.emissive_texture().map(|info| info.texture()),
            ),
            normal_texture: texture_image(images, normal.as_ref().map(|info| info.texture())),
            occlusion_texture: texture_image(images, occlusion.as_ref().map(|info| info.texture())),
        },
    }
}

/// Clones the selected image for one texture slot (`None` = untextured).
/// The resolved table is texture-indexed, not image-indexed: optional Basis
/// selection may choose different sources for textures sharing a KTX2 image.
///
/// Image indices come from `Gltf::from_slice` validation, so `.get` only
/// misses on hand-built nonsense — which maps to `None`, never a panic.
fn texture_image(
    images: &[LoadedImage],
    texture: Option<gltf::Texture<'_>>,
) -> Option<LoadedImage> {
    images.get(texture?.index()).cloned()
}

/// The `NORMAL`, `TEXCOORD_0` and `TANGENT` lanes of a primitive with
/// `vertex_count` vertices; a missing or miscounted lane is `None`.
fn read_shading<'a, 's, F>(reader: &gltf::mesh::Reader<'a, 's, F>, vertex_count: usize) -> Shading
where
    F: Clone + Fn(Buffer<'a>) -> Option<&'s [u8]>,
{
    let normals = reader
        .read_normals()
        .map(Iterator::collect)
        .filter(|normals: &Vec<[f32; VEC3_COMPONENTS]>| normals.len() == vertex_count);
    let uvs = reader
        .read_tex_coords(0)
        .map(collect_tex_coords)
        .filter(|uvs: &Vec<[f32; 2]>| uvs.len() == vertex_count);
    let tangents = reader
        .read_tangents()
        .map(Iterator::collect)
        .filter(|tangents: &Vec<[f32; 4]>| tangents.len() == vertex_count);
    (normals, uvs, tangents)
}

/// Positions and triangle indices of one primitive.
type Soup = (Vec<[f32; VEC3_COMPONENTS]>, Vec<u32>);

/// Normals, texture coordinates and tangents of one primitive.
type Shading = (
    Option<Vec<[f32; VEC3_COMPONENTS]>>,
    Option<Vec<[f32; 2]>>,
    Option<Vec<[f32; 4]>>,
);

/// Casts index iterators (`u8`/`u16`/`u32`) to `u32`.
fn collect_indices(indices: ReadIndices<'_>) -> Vec<u32> {
    match indices {
        ReadIndices::U8(iter) => iter.map(u32::from).collect(),
        ReadIndices::U16(iter) => iter.map(u32::from).collect(),
        ReadIndices::U32(iter) => iter.collect(),
    }
}

/// Normalizes `TEXCOORD_0` (`u8`/`u16`/`f32`) to `f32` pairs.
fn collect_tex_coords(tex: ReadTexCoords<'_>) -> Vec<[f32; 2]> {
    tex.into_f32().collect()
}

/// Reads `mesh.extras.targetNames` (Khronos morph-target names; `[]` when
/// absent or malformed). Non-string entries are dropped.
fn read_target_names(mesh: &gltf::mesh::Mesh<'_>) -> Vec<String> {
    mesh.extras()
        .as_ref()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw.get()).ok())
        .and_then(|extras| extras.get("targetNames").cloned())
        .and_then(|value| value.as_array().cloned())
        .map(|names| {
            names
                .iter()
                .filter_map(|name| name.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{
        self, FixtureIndices, FixtureInfluence, FixtureMaterial, FixtureNode, FixtureSkin,
        FixtureWeightsKind, build_glb, build_gltf, load_triangle, skinned_triangle, triangle,
    };

    fn local_arrays(transform: &ornis_core::Transform) -> ([f32; 3], [f32; 4], [f32; 3]) {
        (
            transform.translation.to_array(),
            transform.rotation.get().to_array(),
            transform.scale.to_array(),
        )
    }

    #[test]
    fn parses_triangle_glb_verbatim() {
        let scene = load_triangle();
        assert_eq!(scene.name, "tri-scene");
        assert_eq!(scene.primitives.len(), 1);
        assert_eq!(scene.nodes.len(), 1);
        assert_eq!(scene.nodes[0].name.as_deref(), Some("tri-node"));
        assert_eq!(scene.nodes[0].parent, None);
        assert_eq!(scene.roots, vec![crate::NodeIdx(0)]);
        let (translation, rotation, scale) = local_arrays(&scene.nodes[0].local);
        assert_eq!(translation, [1.0, 2.0, 3.0]);
        assert_eq!(rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(scale, [1.0, 1.0, 1.0]);
        assert_eq!(
            scene.primitives[0].mesh.positions,
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        );
        assert_eq!(scene.primitives[0].mesh.indices, vec![0, 1, 2]);
        assert_eq!(
            scene.primitives[0].mesh.normals,
            Some(vec![[0.0, 0.0, 1.0]; 3])
        );
        assert_eq!(
            scene.primitives[0].mesh.uvs,
            Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]])
        );
        assert_eq!(
            scene.primitives[0].mesh.resolved_normals(),
            vec![[0.0, 0.0, 1.0]; 3]
        );
        assert_eq!(
            scene.primitives[0].mesh.resolved_uvs(),
            vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]
        );
        let tangents = scene.primitives[0].mesh.resolved_tangents();
        assert_eq!(tangents.len(), 3);
        for tangent in tangents {
            assert!((tangent[0] - 1.0).abs() < 1e-5, "{tangent:?}");
            assert_eq!(tangent[3], 1.0);
        }
        assert_eq!(scene.primitives[0].material.normal_scale, 1.0);
        assert_eq!(scene.primitives[0].material.occlusion_strength, 1.0);
        assert_eq!(scene.stats.nodes_visited, 1);
        assert_eq!(scene.stats.primitives_total, 1);
        assert_eq!(scene.stats.entities, 1);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn normal_map_import_splits_mirrored_corners_and_skin() {
        let mut fixture = skinned_triangle();
        fixture.positions.push([-1.0, 0.0, 0.0]);
        fixture.normals = Some(vec![[0.0, 0.0, 1.0]; 4]);
        fixture.uvs = Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0]]);
        fixture.indices = FixtureIndices::U16(vec![0, 1, 2, 0, 2, 3]);
        let influence = fixture.influence.as_mut().unwrap();
        influence.joints.push([0; 4]);
        influence.weights.push([1.0, 0.0, 0.0, 0.0]);
        // qual:allow(dry, fragment) reason: "the seam test builds the same one-pixel normal image to force a bake"
        fixture.images.push(fixtures::FixtureImage {
            width: 1,
            height: 1,
            rgba: vec![128, 128, 255, 255],
            encoding: fixtures::FixtureEncoding::Png,
            storage: fixtures::FixtureImageStorage::BufferView,
            mime_override: None,
        });
        fixture.normal_texture = Some(0);
        let model = load_slice(&build_glb(&fixture)).unwrap();
        let source = &model.primitives[0].mesh;
        assert_eq!(source.positions.len(), 4);
        assert_eq!(source.indices, [0, 1, 2, 0, 2, 3]);
        let crate::TexturedView::Ready(mesh) = &source.textured_view else {
            panic!("expected baked view");
        };
        assert_eq!(mesh.positions.len(), 6);
        assert_eq!(mesh.indices, [0, 1, 2, 4, 5, 3]);
        assert_eq!(mesh.positions[4], mesh.positions[0]);
        assert_eq!(mesh.positions[5], mesh.positions[2]);
        assert_eq!(
            mesh.joints.as_ref().unwrap()[4],
            mesh.joints.as_ref().unwrap()[0]
        );
        assert_eq!(
            mesh.weights.as_ref().unwrap()[5],
            mesh.weights.as_ref().unwrap()[2]
        );
        let tangents = mesh.tangents.as_ref().unwrap();
        assert_eq!(tangents[0], [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(tangents[4], [-1.0, 0.0, 0.0, -1.0]);
        assert_eq!(mesh.try_resolved_tangents().unwrap(), *tangents);
        let source_tangents = source.resolved_tangents();
        assert_eq!(source_tangents.len(), source.positions.len());
        assert_eq!(source_tangents, tangents[..source.positions.len()]);
        assert_eq!(source_tangents[3][3], -1.0);
        fixture.normals.as_mut().unwrap()[0] = [0.0; 3];
        let model = load_slice(&build_glb(&fixture)).unwrap();
        assert!(matches!(
            model.primitives[0].mesh.textured_view,
            crate::TexturedView::Failed(ornis_texture::TangentError::InvalidMesh)
        ));
    }

    #[test]
    fn normal_map_seams_leave_legacy_topology_and_normals_unchanged() {
        let mut fixture = skinned_triangle();
        fixture.positions.push([-1.0, 0.0, 1.0]);
        fixture.normals = None;
        fixture.uvs = Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0]]);
        fixture.indices = FixtureIndices::U16(vec![0, 1, 2, 0, 2, 3]);
        let influence = fixture.influence.as_mut().unwrap();
        influence.joints.push([0; 4]);
        influence.weights.push([1.0, 0.0, 0.0, 0.0]);
        let baseline = load_slice(&build_glb(&fixture)).unwrap();
        fixture.images.push(fixtures::FixtureImage {
            width: 1,
            height: 1,
            rgba: vec![128, 128, 255, 255],
            encoding: fixtures::FixtureEncoding::Png,
            storage: fixtures::FixtureImageStorage::BufferView,
            mime_override: None,
        });
        fixture.normal_texture = Some(0);
        let model = load_slice(&build_glb(&fixture)).unwrap();
        let source = &model.primitives[0].mesh;
        let old = &baseline.primitives[0].mesh;
        assert_eq!(source.positions, old.positions);
        assert_eq!(source.indices, old.indices);
        assert_eq!(source.normals, None);
        let normal = source.resolved_normals()[0];
        let inv = 1.0 / 5.0_f32.sqrt();
        assert!((normal[0] - inv).abs() < 1e-6);
        assert!((normal[1]).abs() < 1e-6);
        assert!((normal[2] - 2.0 * inv).abs() < 1e-6);
        let crate::TexturedView::Ready(view) = &source.textured_view else {
            panic!("expected seam-split view");
        };
        assert!(view.positions.len() > source.positions.len());
        assert_eq!(view.normals.as_ref().unwrap()[0], normal);
        for (&source_index, &view_index) in source.indices.iter().zip(&view.indices) {
            let (source_index, view_index) = (source_index as usize, view_index as usize);
            assert_eq!(view.positions[view_index], source.positions[source_index]);
            assert_eq!(
                view.normals.as_ref().unwrap()[view_index],
                source.resolved_normals()[source_index]
            );
            assert_eq!(
                view.joints.as_ref().unwrap()[view_index],
                source.joints.as_ref().unwrap()[source_index]
            );
            assert_eq!(
                view.weights.as_ref().unwrap()[view_index],
                source.weights.as_ref().unwrap()[source_index]
            );
        }
    }

    #[test]
    fn seam_split_preserves_all_morph_lanes_and_resolved_attributes() {
        let mut mesh = LoadedMesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [-1.0, 0.0, 0.0],
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
            normals: None,
            uvs: Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0]]),
            joints: Some(vec![[0, 1, 2, 3], [1, 2, 3, 4], [2, 3, 4, 5], [3, 4, 5, 6]]),
            weights: Some(vec![[0.4, 0.3, 0.2, 0.1]; 4]),
            morph_targets: vec![crate::LoadedMorphTarget {
                positions: vec![
                    [1.0, 0.0, 0.0],
                    [2.0, 0.0, 0.0],
                    [3.0, 0.0, 0.0],
                    [4.0, 0.0, 0.0],
                ],
                normals: Some(vec![
                    [0.0, 1.0, 0.0],
                    [0.0, 2.0, 0.0],
                    [0.0, 3.0, 0.0],
                    [0.0, 4.0, 0.0],
                ]),
                tangents: Some(vec![
                    [0.0, 0.0, 1.0],
                    [0.0, 0.0, 2.0],
                    [0.0, 0.0, 3.0],
                    [0.0, 0.0, 4.0],
                ]),
            }],
            morph_weights: vec![0.5],
            target_names: vec!["morph".to_string()],
            tangents: None,
            textured_view: crate::TexturedView::NotRequired,
        };
        let source = mesh.clone();
        let old_normals = source.resolved_normals();
        bake_tangents(&mut mesh).unwrap();
        assert_eq!(mesh.indices, [0, 1, 2, 4, 5, 3]);
        assert_eq!(mesh.normals.as_ref().unwrap()[4], old_normals[0]);
        let target = &mesh.morph_targets[0];
        assert_eq!(target.positions[4], target.positions[0]);
        assert_eq!(target.positions[5], target.positions[2]);
        assert_eq!(target.normals.as_ref().unwrap().len(), 6);
        assert_eq!(target.tangents.as_ref().unwrap().len(), 6);
        assert_eq!(mesh.morph_weights, [0.5]);
        for (&source_index, &view_index) in source.indices.iter().zip(&mesh.indices) {
            let (s, v) = (source_index as usize, view_index as usize);
            assert_eq!(
                mesh.joints.as_ref().unwrap()[v],
                source.joints.as_ref().unwrap()[s]
            );
            assert_eq!(
                mesh.weights.as_ref().unwrap()[v],
                source.weights.as_ref().unwrap()[s]
            );
            assert_eq!(target.positions[v], source.morph_targets[0].positions[s]);
            assert_eq!(
                target.normals.as_ref().unwrap()[v],
                source.morph_targets[0].normals.as_ref().unwrap()[s]
            );
            assert_eq!(
                target.tangents.as_ref().unwrap()[v],
                source.morph_targets[0].tangents.as_ref().unwrap()[s]
            );
        }
    }

    #[test]
    fn parses_same_document_as_gltf_data_uri() {
        let json = build_gltf(&triangle());
        let scene = load_slice(json.as_bytes()).expect("data-uri gltf parses");
        assert_eq!(scene.primitives.len(), 1);
        assert_eq!(
            scene.primitives[0].mesh.positions,
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        );
        assert_eq!(scene.primitives[0].mesh.indices, vec![0, 1, 2]);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn unindexed_soup_sequences_indices() {
        let mut fixture = triangle();
        fixture.indices = FixtureIndices::Sequential;
        let scene = load_slice(&build_glb(&fixture)).expect("unindexed parses");
        assert_eq!(scene.primitives[0].mesh.indices, vec![0, 1, 2]);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn u8_and_u32_indices_decode() {
        for indices in [
            FixtureIndices::U8(vec![0, 1, 2]),
            FixtureIndices::U32(vec![0, 1, 2]),
        ] {
            let mut fixture = triangle();
            fixture.indices = indices;
            let scene = load_slice(&build_glb(&fixture)).expect("indices decode");
            assert_eq!(scene.primitives[0].mesh.indices, vec![0, 1, 2]);
            assert!(scene.stats.is_clean());
        }
    }

    #[test]
    fn trs_maps_verbatim_for_root_node() {
        let half = std::f32::consts::FRAC_PI_4;
        let mut fixture = triangle();
        fixture.nodes[0].rotation = Some([0.0, half.sin(), 0.0, half.cos()]);
        fixture.nodes[0].scale = Some([2.0, 0.5, 4.0]);
        let scene = load_slice(&build_glb(&fixture)).expect("trs parses");
        let (translation, rotation, scale) = local_arrays(&scene.nodes[0].local);
        assert_eq!(translation, [1.0, 2.0, 3.0]);
        // Local TRS round-trips through matrices: exact for translation,
        // epsilon for rotation/scale.
        let want_rotation = [0.0, half.sin(), 0.0, half.cos()];
        for (got, want) in rotation.iter().zip(want_rotation) {
            assert!((got - want).abs() < 1e-6, "rotation {rotation:?}");
        }
        for (got, want) in scale.iter().zip([2.0, 0.5, 4.0]) {
            assert!((got - want).abs() < 1e-6, "scale {scale:?}");
        }
    }

    #[test]
    fn child_world_transform_composes() {
        let mut fixture = triangle();
        fixture.nodes = vec![
            FixtureNode {
                name: None,
                mesh: false,
                skin: None,
                translation: Some([10.0, 0.0, 0.0]),
                rotation: None,
                scale: None,
                matrix: None,
                children: vec![1],
            },
            FixtureNode {
                name: Some("child".to_string()),
                mesh: true,
                skin: None,
                translation: Some([0.0, 5.0, 0.0]),
                rotation: None,
                scale: None,
                matrix: None,
                children: Vec::new(),
            },
        ];
        let scene = load_slice(&build_glb(&fixture)).expect("hierarchy parses");
        assert_eq!(scene.nodes.len(), 2, "mesh-less parent is kept");
        assert!(scene.nodes[0].primitives.is_empty());
        assert_eq!(scene.nodes[0].parent, None);
        assert_eq!(scene.primitives.len(), 1);
        assert_eq!(scene.primitives[0].node, crate::NodeIdx(1));
        assert_eq!(scene.nodes[1].name.as_deref(), Some("child"));
        assert_eq!(scene.nodes[1].parent, Some(crate::NodeIdx(0)));
        assert_eq!(
            scene
                .world_transform(crate::NodeIdx(1))
                .translation
                .to_array(),
            [10.0, 5.0, 0.0]
        );
        assert_eq!(scene.stats.nodes_visited, 2);
        assert!(scene.children(crate::NodeIdx(0)).eq([crate::NodeIdx(1)]));
    }

    #[test]
    fn matrix_node_decomposes_to_trs() {
        // Column-major translation matrix for [7, 8, 9].
        let mut fixture = triangle();
        fixture.nodes[0].translation = None;
        fixture.nodes[0].matrix = Some([
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            7.0, 8.0, 9.0, 1.0,
        ]);
        let scene = load_slice(&build_glb(&fixture)).expect("matrix parses");
        let (translation, rotation, scale) = local_arrays(&scene.nodes[0].local);
        assert_eq!(translation, [7.0, 8.0, 9.0]);
        assert_eq!(rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(scale, [1.0, 1.0, 1.0]);
    }

    #[test]
    fn skinned_primitive_imports_with_skin_link() {
        // Phase C: `JOINTS_0`/`WEIGHTS_0` no longer skip the primitive — the
        // influences import verbatim (already canonical here) and the node
        // `skin` resolves to the scene-level table.
        let scene = load_slice(&build_glb(&skinned_triangle())).expect("skinned parses");
        assert_eq!(scene.primitives.len(), 1);
        assert_eq!(
            scene.primitives[0].mesh.joints,
            Some(vec![[0, 0, 0, 0]; 3]),
            "u8 joints widen to u16"
        );
        assert_eq!(
            scene.primitives[0].mesh.weights,
            Some(vec![[1.0, 0.0, 0.0, 0.0]; 3]),
            "unit weights stay canonical"
        );
        assert_eq!(
            scene.nodes[scene.primitives[0].node.index()].skin,
            Some(0),
            "node skin links to skins[0]"
        );
        assert_eq!(scene.skins.len(), 1);
        assert_eq!(scene.skins[0].parents, vec![-1], "single joint is a root");
        assert_eq!(scene.skins[0].joint_names, vec!["tri-node".to_string()]);
        assert_eq!(scene.stats.primitives_total, 1);
        assert_eq!(scene.stats.entities, 1);
        assert_eq!(scene.stats.skipped_skinned, 0);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn unskinned_primitive_has_no_influences() {
        // Classic path is untouched: no skin attributes, no skin link.
        let scene = load_triangle();
        assert_eq!(scene.primitives[0].mesh.joints, None);
        assert_eq!(scene.primitives[0].mesh.weights, None);
        assert_eq!(scene.nodes[scene.primitives[0].node.index()].skin, None);
        assert!(scene.skins.is_empty());
    }

    #[test]
    fn weights_normalize_and_zero_sum_falls_back() {
        // `[2, 2, 0, 0]` → `[0.5, 0.5, 0, 0]`; all-zero → `(1,0,0,0)` on
        // the first slot (design §2.1 rule, joints untouched).
        let mut fixture = skinned_triangle();
        let influence = fixture.influence.as_mut().expect("skinned fixture");
        influence.weights = vec![
            [2.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
        ];
        let scene = load_slice(&build_glb(&fixture)).expect("weights parse");
        assert_eq!(
            scene.primitives[0].mesh.weights,
            Some(vec![
                [0.5, 0.5, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
            ])
        );
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn u16_joints_and_u8_weights_decode() {
        // Non-default storage widths: `u16` joints pass through, `u8`
        // weights scale back (`255 → 1.0`, renormalized); `u16` weights
        // scale by `65535` the same way.
        let mut fixture = skinned_triangle();
        let influence = fixture.influence.as_mut().expect("skinned fixture");
        influence.joints_u16 = true;
        influence.joints = vec![[1, 2, 3, 4], [0, 0, 0, 0], [5, 6, 7, 8]];
        influence.weights_kind = FixtureWeightsKind::U8;
        influence.weights = vec![[1.0, 0.0, 0.0, 0.0]; 3];
        let scene = load_slice(&build_glb(&fixture)).expect("widths parse");
        assert_eq!(
            scene.primitives[0].mesh.joints,
            Some(vec![[1, 2, 3, 4], [0, 0, 0, 0], [5, 6, 7, 8]])
        );
        assert_eq!(
            scene.primitives[0].mesh.weights,
            Some(vec![[1.0, 0.0, 0.0, 0.0]; 3])
        );
        assert!(scene.stats.is_clean());

        let influence = fixture.influence.as_mut().expect("skinned fixture");
        influence.weights_kind = FixtureWeightsKind::U16;
        let scene = load_slice(&build_glb(&fixture)).expect("u16 weights parse");
        assert_eq!(
            scene.primitives[0].mesh.weights,
            Some(vec![[1.0, 0.0, 0.0, 0.0]; 3])
        );
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn second_influence_set_truncates_to_top4() {
        // `JOINTS_1`/`WEIGHTS_1` add a heavier fifth influence on vertex 0:
        // the lightest set-0 weight drops out, the rest renormalize.
        let mut fixture = skinned_triangle();
        let influence = fixture.influence.as_mut().expect("skinned fixture");
        influence.weights = vec![
            [0.1, 0.2, 0.3, 0.4],
            [1.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
        ];
        influence.extra = Some((
            vec![[9, 9, 9, 9], [0, 0, 0, 0], [0, 0, 0, 0]],
            vec![
                [0.0, 0.0, 0.0, 5.0],
                [0.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            ],
        ));
        let scene = load_slice(&build_glb(&fixture)).expect("two sets parse");
        let (joints, weights) = (
            scene.primitives[0]
                .mesh
                .joints
                .clone()
                .expect("joints kept"),
            scene.primitives[0]
                .mesh
                .weights
                .clone()
                .expect("weights kept"),
        );
        // Vertex 0 keeps the four heaviest: 5.0 (joint 9), 0.4, 0.3, 0.2 —
        // the 0.1 influence is truncated, weights renormalize over 5.9.
        assert_eq!(joints[0], [9, 0, 0, 0]);
        let sum = 5.0 + 0.4 + 0.3 + 0.2;
        for (got, want) in weights[0]
            .iter()
            .zip([5.0 / sum, 0.4 / sum, 0.3 / sum, 0.2 / sum])
        {
            assert!((got - want).abs() < 1e-6, "top-4 weights {weights:?}");
        }
        // Untouched vertices keep their set-0 data.
        assert_eq!(joints[1], [0, 0, 0, 0]);
        assert_eq!(weights[1], [1.0, 0.0, 0.0, 0.0]);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn skin_parents_follow_node_hierarchy() {
        // Root joint 0 with child joint 1: `parents == [-1, 0]`, names from
        // the nodes, and the mesh node links the shared skin once.
        let mut fixture = skinned_triangle();
        fixture.nodes = vec![
            FixtureNode {
                name: Some("root".to_string()),
                mesh: false,
                skin: None,
                translation: None,
                rotation: None,
                scale: None,
                matrix: None,
                children: vec![1],
            },
            FixtureNode {
                name: Some("tip".to_string()),
                mesh: true,
                skin: Some(0),
                translation: Some([1.0, 0.0, 0.0]),
                rotation: None,
                scale: None,
                matrix: None,
                children: Vec::new(),
            },
        ];
        fixture.roots = vec![0];
        fixture.skins = vec![FixtureSkin {
            joints: vec![0, 1],
            inverse_bind: None,
            name: Some("arm".to_string()),
            skeleton: Some(0),
        }];
        let scene = load_slice(&build_glb(&fixture)).expect("hierarchy skin parses");
        assert_eq!(scene.primitives.len(), 1);
        assert_eq!(scene.nodes[scene.primitives[0].node.index()].skin, Some(0));
        assert_eq!(scene.skins[0].parents, vec![-1, 0]);
        assert_eq!(
            scene.skins[0].joint_names,
            vec!["root".to_string(), "tip".to_string()]
        );
        // Identity fallback: no `inverseBindMatrices` in the fixture.
        assert_eq!(scene.skins[0].inverse_bind.len(), 2);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn inverse_bind_matrices_import_verbatim() {
        // A non-identity bind (translation +X on joint 0) survives the
        // import in column-major layout.
        let mut fixture = skinned_triangle();
        let skin = fixture
            .skins
            .get_mut(0)
            .expect("skinned fixture has a skin");
        skin.inverse_bind = Some(vec![[
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            5.0, 0.0, 0.0, 1.0,
        ]]);
        let scene = load_slice(&build_glb(&fixture)).expect("bind parses");
        let bind = &scene.skins[0].inverse_bind[0];
        assert_eq!(bind[3], [5.0, 0.0, 0.0, 1.0], "translation column kept");
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn joint_animation_assembles_skel_clip() {
        // Animated joint (node 0 is the skin's only joint): two `LINEAR`
        // translation clips assemble to skeletal clips, nothing object-side.
        let mut fixture = skinned_triangle();
        fixture.animations = 2;
        let scene = load_slice(&build_glb(&fixture)).expect("animated parses");
        assert_eq!(scene.primitives.len(), 1, "skin still imports");
        assert_eq!(scene.skel_clips.len(), 2);
        assert!(scene.anim_clips.is_empty());
        for clip in &scene.skel_clips {
            assert_eq!(clip.duration, 1.0);
            assert_eq!(clip.tracks.len(), 1);
            let track = &clip.tracks[0];
            assert_eq!(track.joint, 0);
            assert_eq!(track.node, crate::NodeIdx(0));
            assert_eq!(track.translation.keys.len(), 2);
            assert_eq!(track.translation.keys[0].time, 0.0);
            assert_eq!(track.translation.keys[1].time, 1.0);
            assert_eq!(track.translation.keys[1].value, [1.0, 0.0, 0.0]);
            assert_eq!(
                track.translation.interpolation,
                crate::LoadedInterpolation::Linear
            );
            // Untargeted joint channels stay empty (= rest, not untouched).
            assert!(track.rotation.keys.is_empty());
            assert!(track.scale.keys.is_empty());
        }
        assert_eq!(scene.stats.skipped_clips, 0);
        assert_eq!(scene.stats.skipped_cubicspline, 0);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn plain_node_animation_assembles_anim_clip() {
        // Unskinned node: one `LINEAR` translation clip assembles to an
        // object clip keyed by node index, nothing skeletal-side.
        let mut fixture = triangle();
        fixture.animations = 1;
        let scene = load_slice(&build_glb(&fixture)).expect("animated parses");
        assert!(scene.skel_clips.is_empty());
        assert_eq!(scene.anim_clips.len(), 1);
        let clip = &scene.anim_clips[0];
        assert_eq!(clip.name, "clip_0");
        assert_eq!(clip.duration, 1.0);
        assert!(clip.looping);
        assert_eq!(clip.tracks.len(), 1);
        let track = &clip.tracks[0];
        assert_eq!(track.node, crate::NodeIdx(0));
        assert_eq!(track.translation.keys.len(), 2);
        assert_eq!(track.translation.keys[1].value, [1.0, 0.0, 0.0]);
        assert_eq!(
            track.translation.interpolation,
            crate::LoadedInterpolation::Linear
        );
        // Untargeted object channels stay empty (= untouched, size survives).
        assert!(track.rotation.keys.is_empty());
        assert!(track.scale.keys.is_empty());
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn step_interpolation_assembles_stepped_tracks() {
        let mut fixture = triangle();
        fixture.animations = 1;
        fixture.anim_interp = crate::fixtures::FixtureInterp::Step;
        let scene = load_slice(&build_glb(&fixture)).expect("step parses");
        assert_eq!(scene.anim_clips.len(), 1);
        assert_eq!(
            scene.anim_clips[0].tracks[0].translation.interpolation,
            crate::LoadedInterpolation::Step
        );
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn cubicspline_translation_assembles_cubic_track() {
        // `CUBICSPLINE` assembles now: keys carry the vertex values,
        // tangents land in the cubic lanes in (in, value, out) order —
        // no skip counters, duration from the cubic keys.
        let mut fixture = triangle();
        fixture.animations = 1;
        fixture.anim_interp = crate::fixtures::FixtureInterp::CubicSpline;
        let scene = load_slice(&build_glb(&fixture)).expect("spline parses");
        assert_eq!(scene.anim_clips.len(), 1);
        assert_eq!(scene.anim_clips[0].duration, 1.0);
        let track = &scene.anim_clips[0].tracks[0];
        assert_eq!(track.translation.keys.len(), 2);
        assert_eq!(track.translation.keys[0].time, 0.0);
        assert_eq!(track.translation.keys[1].time, 1.0);
        assert_eq!(track.translation.keys[0].value, [0.0, 0.0, 0.0]);
        assert_eq!(track.translation.keys[1].value, [1.0, 0.0, 0.0]);
        match &track.translation.interpolation {
            crate::LoadedInterpolation::Cubic {
                in_tangents,
                out_tangents,
            } => {
                assert_eq!(in_tangents, &vec![[10.0, 0.0, 0.0], [11.0, 0.0, 0.0]]);
                assert_eq!(out_tangents, &vec![[20.0, 0.0, 0.0], [21.0, 0.0, 0.0]]);
            }
            other => panic!("expected cubic interpolation, got {other:?}"),
        }
        assert!(track.rotation.keys.is_empty());
        assert!(track.scale.keys.is_empty());
        assert_eq!(scene.stats.skipped_cubicspline, 0);
        assert_eq!(scene.stats.skipped_clips, 0);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn cubicspline_on_joint_assembles_skel_track() {
        // Same split on the joint side: the skinned node routes to a
        // skeletal clip with a cubic translation lane.
        let mut fixture = skinned_triangle();
        fixture.animations = 1;
        fixture.anim_interp = crate::fixtures::FixtureInterp::CubicSpline;
        let scene = load_slice(&build_glb(&fixture)).expect("spline parses");
        assert_eq!(scene.skel_clips.len(), 1);
        assert!(scene.anim_clips.is_empty());
        assert_eq!(scene.skel_clips[0].duration, 1.0);
        let track = &scene.skel_clips[0].tracks[0];
        assert_eq!(track.joint, 0);
        assert_eq!(track.translation.keys.len(), 2);
        assert_eq!(track.translation.keys[1].value, [1.0, 0.0, 0.0]);
        match &track.translation.interpolation {
            crate::LoadedInterpolation::Cubic {
                in_tangents,
                out_tangents,
            } => {
                assert_eq!(in_tangents, &vec![[10.0, 0.0, 0.0], [11.0, 0.0, 0.0]]);
                assert_eq!(out_tangents, &vec![[20.0, 0.0, 0.0], [21.0, 0.0, 0.0]]);
            }
            other => panic!("expected cubic interpolation, got {other:?}"),
        }
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn cubicspline_rotation_normalizes_values_keeps_tangents_raw() {
        // Rotation values normalize to unit length (identity fallback, as
        // in the linear path); tangents stay raw derivatives.
        let mut fixture = triangle();
        fixture.animations = 1;
        fixture.anim_path = crate::fixtures::FixtureAnimPath::Rotation;
        fixture.anim_interp = crate::fixtures::FixtureInterp::CubicSpline;
        let scene = load_slice(&build_glb(&fixture)).expect("spline parses");
        assert_eq!(scene.anim_clips.len(), 1);
        let track = &scene.anim_clips[0].tracks[0];
        assert_eq!(track.rotation.keys.len(), 2);
        for key in &track.rotation.keys {
            assert_eq!(key.value, [0.0, 0.0, 0.0, 1.0]);
        }
        match &track.rotation.interpolation {
            crate::LoadedInterpolation::Cubic {
                in_tangents,
                out_tangents,
            } => {
                assert_eq!(
                    in_tangents,
                    &vec![[10.0, 0.0, 0.0, 0.0], [11.0, 0.0, 0.0, 0.0]]
                );
                assert_eq!(
                    out_tangents,
                    &vec![[20.0, 0.0, 0.0, 0.0], [21.0, 0.0, 0.0, 0.0]]
                );
            }
            other => panic!("expected cubic interpolation, got {other:?}"),
        }
        assert!(track.translation.keys.is_empty());
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn cubicspline_scale_assembles_skel_scale() {
        let mut fixture = skinned_triangle();
        fixture.animations = 1;
        fixture.anim_path = crate::fixtures::FixtureAnimPath::Scale;
        fixture.anim_interp = crate::fixtures::FixtureInterp::CubicSpline;
        let scene = load_slice(&build_glb(&fixture)).expect("spline parses");
        assert_eq!(scene.skel_clips.len(), 1);
        let track = &scene.skel_clips[0].tracks[0];
        assert_eq!(track.scale.keys.len(), 2);
        assert_eq!(track.scale.keys[0].value, [1.0, 1.0, 1.0]);
        assert_eq!(track.scale.keys[1].value, [2.0, 2.0, 2.0]);
        match &track.scale.interpolation {
            crate::LoadedInterpolation::Cubic {
                in_tangents,
                out_tangents,
            } => {
                assert_eq!(in_tangents, &vec![[10.0, 0.0, 0.0], [11.0, 0.0, 0.0]]);
                assert_eq!(out_tangents, &vec![[20.0, 0.0, 0.0], [21.0, 0.0, 0.0]]);
            }
            other => panic!("expected cubic interpolation, got {other:?}"),
        }
        assert!(track.translation.keys.is_empty());
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn mixed_interpolations_assemble_in_one_clip() {
        // One animation, three channels: `LINEAR` translation, `STEP`
        // scale, `CUBICSPLINE` rotation — each lane keeps its own blend.
        // The cubic channel runs longest, so the clip duration (2.0)
        // proves cubic keys feed the duration.
        use crate::fixtures::{
            FixtureAnimPath, FixtureChannel, FixtureInterp, build_mixed_clip_glb,
        };
        let glb = build_mixed_clip_glb(&[
            FixtureChannel {
                node: 0,
                path: FixtureAnimPath::Translation,
                interp: FixtureInterp::Linear,
                times: vec![0.0, 1.0],
            },
            FixtureChannel {
                node: 0,
                path: FixtureAnimPath::Rotation,
                interp: FixtureInterp::CubicSpline,
                times: vec![0.0, 2.0],
            },
            FixtureChannel {
                node: 0,
                path: FixtureAnimPath::Scale,
                interp: FixtureInterp::Step,
                times: vec![0.0, 1.0],
            },
        ]);
        let scene = load_slice(&glb).expect("mixed parses");
        assert!(scene.skel_clips.is_empty());
        assert_eq!(scene.anim_clips.len(), 1);
        let clip = &scene.anim_clips[0];
        assert_eq!(clip.name, "mixed");
        assert_eq!(clip.duration, 2.0);
        assert_eq!(clip.tracks.len(), 1);
        let track = &clip.tracks[0];
        assert_eq!(
            track.translation.interpolation,
            crate::LoadedInterpolation::Linear
        );
        assert_eq!(track.translation.keys.len(), 2);
        assert_eq!(track.scale.interpolation, crate::LoadedInterpolation::Step);
        assert_eq!(track.scale.keys.len(), 2);
        assert_eq!(track.rotation.keys.len(), 2);
        assert_eq!(track.rotation.keys[1].time, 2.0);
        match &track.rotation.interpolation {
            crate::LoadedInterpolation::Cubic {
                in_tangents,
                out_tangents,
            } => {
                assert_eq!(in_tangents.len(), 2);
                assert_eq!(out_tangents.len(), 2);
                assert_eq!(in_tangents[0], [10.0, 0.0, 0.0, 0.0]);
                assert_eq!(out_tangents[1], [21.0, 0.0, 0.0, 0.0]);
            }
            other => panic!("expected cubic interpolation, got {other:?}"),
        }
        assert_eq!(scene.stats.skipped_cubicspline, 0);
        assert_eq!(scene.stats.skipped_clips, 0);
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn malformed_cubicspline_skips_with_counter() {
        // Output count (`4`) is not `3`× the input count (`2`): genuinely
        // unassemblable, so the channel counts and the trackless clip too.
        let mut fixture = triangle();
        fixture.animations = 1;
        fixture.anim_interp = crate::fixtures::FixtureInterp::CubicSpline;
        fixture.anim_output_len_override = Some(4);
        let scene = load_slice(&build_glb(&fixture)).expect("malformed spline parses");
        assert!(scene.skel_clips.is_empty());
        assert!(scene.anim_clips.is_empty());
        assert_eq!(scene.stats.skipped_cubicspline, 1);
        assert_eq!(scene.stats.skipped_clips, 1);
        assert!(!scene.stats.is_clean());
    }

    #[test]
    fn object_track_rest_is_the_authored_node_transform() {
        // Node 0 is authored at (1, 2, 3) and is not a joint, so its track is
        // an object track: the rest it blends toward is that node transform.
        let mut fixture = triangle();
        fixture.animations = 1;
        let scene = load_slice(&build_glb(&fixture)).expect("object clip parses");
        let rest = scene.anim_clips[0].tracks[0].rest;
        assert_eq!(rest.translation, [1.0, 2.0, 3.0]);
        assert!(
            (rest.rotation[3] - 1.0).abs() < 1e-6,
            "got {:?}",
            rest.rotation
        );
        assert_eq!(rest.scale, [1.0, 1.0, 1.0]);
    }

    #[test]
    fn rotation_path_assembles_normalized_quats() {
        let mut fixture = triangle();
        fixture.animations = 1;
        fixture.anim_path = crate::fixtures::FixtureAnimPath::Rotation;
        let scene = load_slice(&build_glb(&fixture)).expect("rotation parses");
        assert_eq!(scene.anim_clips.len(), 1);
        let track = &scene.anim_clips[0].tracks[0];
        assert_eq!(track.rotation.keys.len(), 2);
        for key in &track.rotation.keys {
            let length_squared: f32 = key
                .value
                .iter()
                .map(|component| component * component)
                .sum();
            assert!((length_squared - 1.0).abs() < 1e-6);
        }
        assert!(track.translation.keys.is_empty());
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn scale_path_on_joint_assembles_skel_scale() {
        let mut fixture = skinned_triangle();
        fixture.animations = 1;
        fixture.anim_path = crate::fixtures::FixtureAnimPath::Scale;
        let scene = load_slice(&build_glb(&fixture)).expect("scale parses");
        assert_eq!(scene.skel_clips.len(), 1);
        let track = &scene.skel_clips[0].tracks[0];
        assert_eq!(track.scale.keys.len(), 2);
        assert_eq!(track.scale.keys[0].value, [1.0, 1.0, 1.0]);
        assert_eq!(track.scale.keys[1].value, [2.0, 2.0, 2.0]);
        assert!(track.translation.keys.is_empty());
        assert!(scene.stats.is_clean());
    }

    #[test]
    fn malformed_skin_attributes_skip_with_counter() {
        // Joints/weights count mismatch with the positions: malformed,
        // never a stub.
        let mut fixture = skinned_triangle();
        fixture.influence = Some(FixtureInfluence {
            joints: vec![[0, 0, 0, 0]; 2],
            joints_u16: false,
            weights: vec![[1.0, 0.0, 0.0, 0.0]; 3],
            weights_kind: FixtureWeightsKind::F32,
            extra: None,
        });
        let scene = load_slice(&build_glb(&fixture)).expect("mismatched parses");
        assert!(scene.primitives.is_empty());
        assert_eq!(scene.stats.skipped_skinned, 1);
        assert!(!scene.stats.is_clean());
    }

    #[test]
    fn lines_mode_skipped_with_counter() {
        let mut fixture = triangle();
        fixture.mode = Some(1);
        let scene = load_slice(&build_glb(&fixture)).expect("lines parses");
        assert!(scene.primitives.is_empty());
        assert_eq!(scene.stats.skipped_non_triangle, 1);
    }

    #[test]
    fn missing_attributes_fall_back_like_custom_mesh_data() {
        let mut fixture = triangle();
        fixture.normals = None;
        fixture.uvs = None;
        let scene = load_slice(&build_glb(&fixture)).expect("bare soup parses");
        let mesh = &scene.primitives[0].mesh;
        assert_eq!(mesh.normals, None);
        assert_eq!(mesh.uvs, None);
        // (1,0,0)×(0,1,0) = (0,0,1): recomputed, not transported.
        assert_eq!(mesh.resolved_normals(), vec![[0.0, 0.0, 1.0]; 3]);
        // +Z-dominant → (x, y) over the unit bounds.
        assert_eq!(
            mesh.resolved_uvs(),
            vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]
        );
    }

    #[test]
    fn authored_normals_are_imported_verbatim() {
        let mut fixture = triangle();
        // A shading normal that deliberately disagrees with the geometric +Z.
        fixture.normals = Some(vec![[0.0, 1.0, 0.0]; 3]);
        let scene = load_slice(&build_glb(&fixture)).expect("authored normals parse");
        let mesh = &scene.primitives[0].mesh;
        assert_eq!(mesh.normals, Some(vec![[0.0, 1.0, 0.0]; 3]));
        assert_eq!(
            mesh.resolved_normals(),
            vec![[0.0, 1.0, 0.0]; 3],
            "NORMAL wins over the smooth recomputation"
        );
    }

    #[test]
    fn bad_index_skipped_with_counter() {
        let mut fixture = triangle();
        fixture.indices = FixtureIndices::U16(vec![0, 1, 9]);
        let scene = load_slice(&build_glb(&fixture)).expect("bad index parses");
        assert!(scene.primitives.is_empty());
        assert_eq!(scene.stats.skipped_bad_index, 1);
    }

    #[test]
    fn empty_positions_skipped_with_counter() {
        let mut fixture = triangle();
        fixture.positions = Vec::new();
        fixture.normals = None;
        fixture.uvs = None;
        let scene = load_slice(&build_glb(&fixture)).expect("empty parses");
        assert!(scene.primitives.is_empty());
        assert_eq!(scene.stats.skipped_empty, 1);
    }

    #[test]
    fn unindexed_non_multiple_of_three_skipped() {
        let mut fixture = triangle();
        fixture.positions.push([2.0, 2.0, 0.0]);
        fixture.normals = Some(vec![[0.0, 0.0, 1.0]; 4]);
        fixture.uvs = Some(vec![[0.0, 0.0]; 4]);
        fixture.indices = FixtureIndices::Sequential;
        let scene = load_slice(&build_glb(&fixture)).expect("quad soup parses");
        assert!(scene.primitives.is_empty());
        assert_eq!(scene.stats.skipped_bad_index, 1);
    }

    #[test]
    fn unnamed_node_stores_none_and_still_imports() {
        // Mesh-name fallbacks live in `scene_from_model` (the node itself
        // only stores the glTF name). An unnamed node stays `None`.
        let mut fixture = triangle();
        fixture.nodes[0].name = None;
        let scene = load_slice(&build_glb(&fixture)).expect("unnamed parses");
        assert_eq!(scene.nodes[0].name, None);
        assert_eq!(scene.primitives.len(), 1);

        fixture.mesh_name = None;
        let scene = load_slice(&build_glb(&fixture)).expect("anonymous parses");
        assert_eq!(scene.nodes[0].name, None);
        assert_eq!(scene.primitives[0].node, crate::NodeIdx(0));
    }

    #[test]
    fn material_factors_map_with_metallic_switch() {
        let mut fixture = triangle();
        fixture.material = Some(FixtureMaterial {
            base_color: [0.25, 0.5, 1.0, 1.0],
            metallic: 0.0,
            roughness: 0.3,
            emission: [1.0, 0.0, 0.0],
        });
        let scene = load_slice(&build_glb(&fixture)).expect("material parses");
        let material = &scene.primitives[0].material;
        assert_eq!(material.base_color, [0.25, 0.5, 1.0]);
        assert_eq!(material.metallic, 0.0);
        assert_eq!(material.roughness, 0.3);
        assert_eq!(material.emission, [1.0, 0.0, 0.0]);
        assert!(!material.is_metallic());

        let scene = load_triangle();
        assert!(scene.primitives[0].material.is_metallic());
    }

    #[test]
    fn metallic_factor_point_three_is_preserved_with_its_texture() {
        // The factor is a number on the loaded material. The
        // metallic-roughness image (B = metallic) stays bound beside it.
        let mut fixture = triangle();
        fixture.material = Some(FixtureMaterial {
            base_color: [0.2, 0.4, 0.6, 1.0],
            metallic: 0.3,
            roughness: 0.55,
            emission: [0.2, 0.0, 0.1],
        });
        fixture.metallic_roughness_texture = Some(0);
        fixture.images = vec![crate::fixtures::FixtureImage {
            width: 1,
            height: 1,
            rgba: vec![0, 128, 64, 255],
            encoding: crate::fixtures::FixtureEncoding::Png,
            storage: crate::fixtures::FixtureImageStorage::BufferView,
            mime_override: None,
        }];
        let scene = load_slice(&build_glb(&fixture)).expect("partial metal parses");
        let material = &scene.primitives[0].material;
        assert!((material.metallic - 0.3).abs() < f32::EPSILON);
        assert_eq!(material.base_color, [0.2, 0.4, 0.6]);
        assert!((material.roughness - 0.55).abs() < f32::EPSILON);
        assert_eq!(material.emission, [0.2, 0.0, 0.1]);
        assert!(!material.is_metallic(), "0.3 is under the legacy cut");
        let image = material
            .textures
            .metallic_roughness_texture
            .as_ref()
            .expect("metallic-roughness still bound");
        assert_eq!(
            image.rgba8().expect("decoded PNG").pixels(),
            &[0, 128, 64, 255]
        );
    }

    #[test]
    fn into_custom_drops_attributes() {
        let scene = load_triangle();
        let (positions, indices) = scene.primitives[0].mesh.clone().into_custom();
        assert_eq!(positions.len(), 3);
        assert_eq!(indices, vec![0, 1, 2]);
    }

    #[test]
    fn triangles_view_round_trips_raw() {
        use crate::{TriIndex, Triangle};
        let scene = load_triangle();
        let tris = scene.primitives[0].mesh.triangles();
        assert_eq!(tris, vec![Triangle::from_raw([0, 1, 2])]);
        assert_eq!(tris[0].as_u32(), [0, 1, 2]);
        assert_eq!(tris[0].index(2), TriIndex::from_raw(2));
        assert_eq!(std::mem::size_of::<Triangle>(), 12);
    }

    #[test]
    fn garbage_bytes_fail_parse() {
        assert!(matches!(
            load_slice(b"definitely not gltf"),
            Err(ImportError::Parse { .. })
        ));
        assert!(matches!(load_slice(&[]), Err(ImportError::Parse { .. })));
    }

    #[test]
    fn parse_error_carries_the_parser_message() {
        let Err(ImportError::Parse { message }) = load_slice(b"definitely not gltf") else {
            panic!("garbage bytes must fail with Parse");
        };
        assert!(!message.is_empty(), "parser message must survive typing");
    }

    #[test]
    fn external_uri_fails_on_slice() {
        let (json, _) = fixtures::build_external_parts();
        assert!(matches!(
            load_slice(json.as_bytes()),
            Err(ImportError::ExternalBuffer(_))
        ));
    }

    #[test]
    fn sceneless_document_fails() {
        let bytes = br#"{"asset":{"version":"2.0"},"scenes":[]}"#;
        assert!(matches!(
            load_slice(bytes),
            Err(ImportError::NoScene) | Err(ImportError::Parse { .. })
        ));
    }

    #[test]
    fn counters_aggregate_across_roots() {
        let mut fixture = triangle();
        fixture.nodes.push(FixtureNode {
            name: Some("lines".to_string()),
            mesh: true,
            skin: None,
            translation: None,
            rotation: None,
            scale: None,
            matrix: None,
            children: Vec::new(),
        });
        fixture.roots = vec![0, 1];
        // Both roots share mesh 0; the mode applies to the single primitive,
        // so emulate the mix by switching the whole primitive to lines and
        // checking aggregation on a second load with triangles.
        fixture.mode = Some(1);
        let skipped = load_slice(&build_glb(&fixture)).expect("lines load");
        assert_eq!(skipped.stats.primitives_total, 2);
        assert_eq!(skipped.stats.skipped_non_triangle, 2);
        assert!(skipped.primitives.is_empty());

        fixture.mode = None;
        let imported = load_slice(&build_glb(&fixture)).expect("triangles load");
        assert_eq!(imported.stats.primitives_total, 2);
        assert_eq!(imported.stats.entities, 2);
        assert!(imported.stats.is_clean());
    }

    #[test]
    fn load_path_reads_glb_and_external_gltf() {
        let dir = std::env::temp_dir().join(format!(
            "ornis-gltf-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let glb_path = dir.join("tri.glb");
        std::fs::write(&glb_path, build_glb(&triangle())).expect("write glb");
        let glb_scene = load_path(&glb_path).expect("glb loads from path");
        assert_eq!(glb_scene.primitives.len(), 1);

        let (json, bin) = fixtures::build_external_parts();
        std::fs::write(dir.join("ext.gltf"), json).expect("write gltf");
        std::fs::write(dir.join("mesh.bin"), bin).expect("write bin");
        let gltf_scene = load_path(&dir.join("ext.gltf")).expect("external gltf loads");
        assert_eq!(gltf_scene.primitives.len(), 1);
        assert_eq!(
            gltf_scene.primitives[0].mesh.positions,
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        );
        std::fs::remove_dir_all(&dir).expect("temp cleanup");
    }

    fn unique_temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ornis-gltf-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn resolve_local_uri_confines_to_base_dir() {
        let base = Path::new("/assets/models");
        assert_eq!(
            resolve_local_uri(base, "mesh.bin").expect("plain"),
            base.join("mesh.bin")
        );
        assert_eq!(
            resolve_local_uri(base, "sub/dir/mesh.bin").expect("subdir"),
            base.join("sub/dir/mesh.bin")
        );
        assert_eq!(
            resolve_local_uri(base, "./mesh.bin").expect("cur dir"),
            base.join("./mesh.bin")
        );
        for bad in [
            "../secret.bin",
            "sub/../../secret.bin",
            "..\\secret.bin",
            "/etc/passwd",
            "\\\\server\\share\\x.bin",
            "C:\\Windows\\x.bin",
            "c:/x.bin",
            "%2e%2e/secret.bin",
            "%2Fetc%2Fpasswd",
            "a%00b.bin",
            "",
            "bad%zzescape.bin",
            "trunc%2",
        ] {
            assert!(
                matches!(
                    resolve_local_uri(base, bad),
                    Err(ImportError::UnsafeUri { .. })
                ),
                "must reject {bad:?}"
            );
        }
        for remote in ["https://example.com/x.bin", "//host/x.bin", "file:///x.bin"] {
            assert!(
                matches!(
                    resolve_local_uri(base, remote),
                    Err(ImportError::ExternalBuffer(_))
                ),
                "must reject remote {remote:?}"
            );
        }
    }

    #[test]
    fn resolve_local_uri_percent_decodes() {
        let base = Path::new("/assets");
        assert_eq!(
            resolve_local_uri(base, "my%20file.bin").expect("space"),
            base.join("my file.bin")
        );
        assert_eq!(
            resolve_local_uri(base, "%D0%BC%D0%BE%D0%B4%D0%B5%D0%BB%D1%8C.bin").expect("utf-8"),
            base.join("модель.bin")
        );
        // Invalid UTF-8 after decoding is rejected, not lossily replaced.
        assert!(matches!(
            resolve_local_uri(base, "%FF.bin"),
            Err(ImportError::UnsafeUri { .. })
        ));
    }

    #[test]
    fn load_path_rejects_buffer_escaping_asset_dir() {
        let root = unique_temp_dir("escape");
        let assets = root.join("assets");
        std::fs::create_dir_all(&assets).expect("assets dir");
        let (json, bin) = fixtures::build_external_parts_with_uri("../outside.bin");
        // The escaping target exists: rejection must come from the URI
        // check, not from a missing file.
        std::fs::write(root.join("outside.bin"), &bin).expect("write outside");
        std::fs::write(assets.join("evil.gltf"), json).expect("write gltf");
        assert!(matches!(
            load_path(&assets.join("evil.gltf")),
            Err(ImportError::UnsafeUri { .. })
        ));

        let absolute = root.join("outside.bin");
        // URIs use `/`: a raw Windows path (`C:\...`) would inject invalid
        // JSON escapes into the hand-built fixture. Normalized, Windows is
        // rejected by the drive check and Unix by the leading slash.
        let uri = absolute
            .to_str()
            .expect("utf-8 temp path")
            .replace('\\', "/");
        let (json, _) = fixtures::build_external_parts_with_uri(&uri);
        std::fs::write(assets.join("abs.gltf"), json).expect("write gltf");
        assert!(matches!(
            load_path(&assets.join("abs.gltf")),
            Err(ImportError::UnsafeUri { .. })
        ));
        std::fs::remove_dir_all(&root).expect("temp cleanup");
    }

    #[test]
    fn load_path_resolves_percent_encoded_sibling() {
        let dir = unique_temp_dir("pct");
        let (json, bin) = fixtures::build_external_parts_with_uri("my%20mesh.bin");
        std::fs::write(dir.join("pct.gltf"), json).expect("write gltf");
        std::fs::write(dir.join("my mesh.bin"), bin).expect("write bin");
        let scene = load_path(&dir.join("pct.gltf")).expect("percent-decoded sibling loads");
        assert_eq!(scene.primitives.len(), 1);
        std::fs::remove_dir_all(&dir).expect("temp cleanup");
    }

    #[test]
    fn meshless_parent_keeps_its_animation_track() {
        // Node 0 is a transform-only parent; the fixture clip targets it.
        // The track must survive and address that node, not be dropped
        // because the parent has no mesh.
        let mut fixture = triangle();
        fixture.nodes = vec![
            FixtureNode {
                name: Some("pivot".to_string()),
                mesh: false,
                skin: None,
                translation: Some([3.0, 0.0, 0.0]),
                rotation: None,
                scale: None,
                matrix: None,
                children: vec![1],
            },
            FixtureNode {
                name: Some("child".to_string()),
                mesh: true,
                skin: None,
                translation: Some([0.0, 4.0, 0.0]),
                rotation: None,
                scale: None,
                matrix: None,
                children: Vec::new(),
            },
        ];
        fixture.roots = vec![0];
        fixture.animations = 1;
        let model = load_slice(&build_glb(&fixture)).expect("parent clip parses");
        assert_eq!(model.nodes.len(), 2);
        assert!(model.nodes[0].primitives.is_empty(), "parent has no mesh");
        assert_eq!(model.node_by_name("pivot"), Some(crate::NodeIdx(0)));
        assert_eq!(model.nodes[1].parent, Some(crate::NodeIdx(0)));
        assert!(model.nodes[0].parent.is_none());
        for (index, node) in model.nodes.iter().enumerate() {
            if let Some(parent) = node.parent {
                assert!(parent.index() < index, "parent before child");
            }
        }
        assert_eq!(model.anim_clips.len(), 1);
        assert!(model.skel_clips.is_empty());
        assert_eq!(model.anim_clips[0].tracks.len(), 1);
        assert_eq!(model.anim_clips[0].tracks[0].node, crate::NodeIdx(0));
        assert_eq!(
            model
                .world_transform(crate::NodeIdx(1))
                .translation
                .to_array(),
            [3.0, 4.0, 0.0]
        );
    }

    /// Starter mannequin: `hand_r` (the file's spelling) sits under
    /// `lowerarm_r`, has no mesh, and its world TRS matches the old
    /// flattened matrix product. A skeletal track still addresses it.
    #[test]
    fn starter_hand_r_keeps_hierarchy_and_world_trs() {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/starter/ual1_standard.glb");
        let bytes = std::fs::read(&path).expect("starter glb");
        let model = load_slice(&bytes).expect("starter imports");
        let hand = model.node_by_name("hand_r").expect("hand_r");
        let parent = model.nodes[hand.index()]
            .parent
            .expect("hand_r has a parent");
        assert_eq!(
            model.nodes[parent.index()].name.as_deref(),
            Some("lowerarm_r")
        );
        assert!(
            model.nodes[hand.index()].primitives.is_empty(),
            "hand_r is mesh-less"
        );
        assert!(
            model.nodes.len() > model.primitives.len(),
            "mesh-less nodes are present"
        );
        assert!(model.children(parent).any(|child| child == hand));
        for (index, node) in model.nodes.iter().enumerate() {
            if let Some(parent) = node.parent {
                assert!(
                    parent.index() < index,
                    "node {index} parent {} is not earlier",
                    parent.index()
                );
            }
        }
        for root in &model.roots {
            assert!(model.nodes[root.index()].parent.is_none());
        }

        let gltf = gltf::Gltf::from_slice(&bytes).expect("reparse");
        let document = &gltf.document;
        let hand_doc = document
            .nodes()
            .find(|node| node.name() == Some("hand_r"))
            .expect("document hand_r")
            .index();
        let (want_t, want_r, want_s) = geom::decompose(&document_world(document, hand_doc));
        let got = model.world_transform(hand);
        for (got, want) in got.translation.to_array().into_iter().zip(want_t) {
            assert!((got - want).abs() < 1e-4, "translation {got} vs {want}");
        }
        for (got, want) in got.rotation.get().to_array().into_iter().zip(want_r) {
            assert!((got - want).abs() < 1e-4, "rotation {got} vs {want}");
        }
        for (got, want) in got.scale.to_array().into_iter().zip(want_s) {
            assert!((got - want).abs() < 1e-4, "scale {got} vs {want}");
        }

        assert!(
            model
                .skel_clips
                .iter()
                .any(|clip| clip.tracks.iter().any(|track| track.node == hand)),
            "hand_r joint track is kept and addressed by node index"
        );
    }

    /// Old flattener: parent world matrix times the node's raw local matrix.
    fn document_world(document: &gltf::Document, index: usize) -> geom::Mat4 {
        let parents = parent_map(document);
        let nodes: Vec<gltf::Node<'_>> = document.nodes().collect();
        let mut chain = vec![index];
        let mut cursor = index;
        while let Some(&parent) = parents.get(&cursor) {
            chain.push(parent);
            cursor = parent;
        }
        chain.reverse();
        let mut world = geom::IDENTITY;
        for node_index in chain {
            let local = local_matrix(&nodes[node_index].transform());
            world = geom::mat_mul(&world, &local);
        }
        world
    }
}
